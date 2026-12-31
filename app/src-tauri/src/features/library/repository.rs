use std::collections::BTreeMap;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::Utc;
use image::imageops::FilterType;
use image::ImageReader;
use rusqlite::{params, Connection};
use uuid::Uuid;
use walkdir::WalkDir;

use crate::features::library::models::{
    BackupResult, Book, BookUpdate, BulkBookUpdate, LibrarySnapshot, NewBookRecord,
};
use crate::features::library::ports::LibraryRepository;
use crate::shared::error::{AppError, AppResult};
use crate::shared::paths::StorageLayout;
use crate::shared::text::{
    compute_decade, compute_reading_minutes, csv_escape, norm_key, normalize_custom_fields,
    normalize_tags,
};

pub fn init_schema(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS books (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            authors TEXT NOT NULL,
            publisher TEXT,
            language TEXT,
            description TEXT,
            series TEXT,
            series_index REAL,
            collection TEXT NOT NULL DEFAULT 'Unsorted',
            percent_read INTEGER NOT NULL DEFAULT 0,
            file_size INTEGER NOT NULL DEFAULT 0,
            cover_ext TEXT,
            kobo_path TEXT,
            added_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS collections (
            name TEXT PRIMARY KEY,
            created_at TEXT NOT NULL
        );
        "#,
    )
    .map_err(|e| AppError::Database(format!("Failed initializing library.db schema: {e}")))?;

    let _ = conn.execute("ALTER TABLE books ADD COLUMN series_index REAL", []);
    let _ = conn.execute("ALTER TABLE books ADD COLUMN pub_year INTEGER", []);
    let _ = conn.execute("ALTER TABLE books ADD COLUMN tags TEXT", []);
    let _ = conn.execute("ALTER TABLE books ADD COLUMN word_count INTEGER", []);
    let _ = conn.execute("ALTER TABLE books ADD COLUMN custom_fields TEXT", []);
    Ok(())
}

pub fn build_catalog_csv(conn: &Connection) -> AppResult<String> {
    let mut stmt = conn
        .prepare("SELECT title, authors, collection, percent_read, series FROM books ORDER BY lower(title) ASC")
        .map_err(|e| AppError::Database(format!("Error generating CSV: {e}")))?;

    let mut out = String::from("\u{feff}title,authors,collection,percent_read,series\n");
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i32>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })
        .map_err(|e| AppError::Database(format!("Error reading CSV rows: {e}")))?;

    for row in rows.flatten() {
        let (title, authors, col, pct, series) = row;
        out.push_str(&format!(
            "{},{},{},{},{}\n",
            csv_escape(&title),
            csv_escape(&authors),
            csv_escape(&col),
            pct,
            csv_escape(series.as_deref().unwrap_or("")),
        ));
    }
    Ok(out)
}

fn get_setting(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
        r.get(0)
    })
    .ok()
}

fn set_setting(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| AppError::Database(format!("Error saving setting {key}: {e}")))?;
    Ok(())
}

fn parse_tags_json(raw: Option<String>) -> Vec<String> {
    raw.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
}

fn parse_custom_fields_json(raw: Option<String>) -> BTreeMap<String, String> {
    raw.and_then(|s| serde_json::from_str::<BTreeMap<String, String>>(&s).ok())
        .unwrap_or_default()
}

fn load_cover_data_url(lib_dir: &Path, id: &str, cover_ext: Option<&str>) -> Option<String> {
    let ext = cover_ext?;
    let path = lib_dir.join("covers").join(format!("{id}.{ext}"));
    let bytes = fs::read(&path).ok()?;
    let mime = match ext {
        "png" => "image/png",
        "webp" => "image/webp",
        _ => "image/jpeg",
    };
    Some(format!("data:{mime};base64,{}", BASE64.encode(bytes)))
}

fn map_book_row(r: &rusqlite::Row<'_>, lib_dir: &Path) -> rusqlite::Result<Book> {
    let id: String = r.get(0)?;
    let cover_ext: Option<String> = r.get(15)?;
    let cover_data_url = load_cover_data_url(lib_dir, &id, cover_ext.as_deref());
    let pub_year: Option<i32> = r.get(6)?;
    let tags = parse_tags_json(r.get(7)?);
    let word_count = r.get::<_, Option<i64>>(8)?.map(|w| w.max(0) as u64);
    let custom_fields = parse_custom_fields_json(r.get(9)?);
    Ok(Book {
        id,
        title: r.get(1)?,
        authors: r.get(2)?,
        publisher: r.get(3)?,
        language: r.get(4)?,
        description: r.get(5)?,
        pub_year,
        decade: compute_decade(pub_year),
        tags,
        word_count,
        reading_minutes: compute_reading_minutes(word_count),
        custom_fields,
        series: r.get(10)?,
        series_index: r.get(11)?,
        collection: r.get(12)?,
        percent_read: r.get(13)?,
        file_size: r.get::<_, i64>(14)? as u64,
        has_cover: cover_data_url.is_some(),
        cover_data_url,
        added_at: r.get(16)?,
        updated_at: r.get(17)?,
    })
}

pub struct SqliteLibraryRepository {
    layout: StorageLayout,
}

impl SqliteLibraryRepository {
    pub fn new(layout: StorageLayout) -> Self {
        Self { layout }
    }

    fn open_db(&self, profile: &str) -> AppResult<(Connection, PathBuf)> {
        let lib_dir = self.layout.profile_dir(profile)?;
        let db_path = lib_dir.join("library.db");
        let conn = Connection::open(&db_path)
            .map_err(|e| AppError::Database(format!("Error opening library.db: {e}")))?;
        init_schema(&conn)?;
        Ok((conn, lib_dir))
    }

    fn read_book_by_id(&self, conn: &Connection, lib_dir: &Path, id: &str) -> AppResult<Book> {
        conn.query_row(
            "SELECT id, title, authors, publisher, language, description, pub_year, tags, word_count, custom_fields, series, series_index, collection, percent_read, file_size, cover_ext, added_at, updated_at
             FROM books WHERE id = ?1",
            [id],
            |r| map_book_row(r, lib_dir),
        )
        .map_err(|e| AppError::NotFound(format!("Book not found: {e}")))
    }
}

impl LibraryRepository for SqliteLibraryRepository {
    fn load_library(&self, profile: &str) -> AppResult<LibrarySnapshot> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let mut stmt = conn
            .prepare(
                "SELECT id, title, authors, publisher, language, description, pub_year, tags, word_count, custom_fields, series, series_index, collection, percent_read, file_size, cover_ext, added_at, updated_at
                 FROM books ORDER BY lower(title) ASC",
            )
            .map_err(|e| AppError::Database(format!("Error querying books: {e}")))?;

        let books = stmt
            .query_map([], |r| map_book_row(r, &lib_dir))
            .map_err(|e| AppError::Database(format!("Error mapping books: {e}")))?
            .flatten()
            .collect();

        let mut custom_collections = Vec::new();
        if let Ok(mut cstmt) = conn.prepare("SELECT name FROM collections ORDER BY lower(name) ASC")
        {
            if let Ok(crows) = cstmt.query_map([], |r| r.get::<_, String>(0)) {
                for name in crows.flatten() {
                    if !name.trim().is_empty() {
                        custom_collections.push(name);
                    }
                }
            }
        }

        Ok(LibrarySnapshot {
            books,
            custom_collections,
            last_backup_dir: get_setting(&conn, "last_backup_dir"),
            last_backup_at: get_setting(&conn, "last_backup_at"),
        })
    }

    fn get_book(&self, profile: &str, id: &str) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        self.read_book_by_id(&conn, &lib_dir, id)
    }

    fn book_exists_by_title_author(
        &self,
        profile: &str,
        title: &str,
        authors: &str,
    ) -> AppResult<bool> {
        let (conn, _) = self.open_db(profile)?;
        let exists: i64 = conn
            .query_row(
                "SELECT count(*) FROM books WHERE lower(title) = lower(?1) AND lower(authors) = lower(?2)",
                params![title, authors],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Ok(exists > 0)
    }

    fn insert_book(
        &self,
        profile: &str,
        record: &NewBookRecord,
        src_epub: &Path,
    ) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let id = Uuid::new_v4().to_string();
        let book_dir = lib_dir.join("books").join(&id);
        fs::create_dir_all(&book_dir)
            .map_err(|e| AppError::Io(format!("Error creating book directory: {e}")))?;
        let dst_epub = book_dir.join("book.epub");
        fs::copy(src_epub, &dst_epub)
            .map_err(|e| AppError::Io(format!("Error copying EPUB: {e}")))?;
        let file_size = fs::metadata(&dst_epub).map(|m| m.len()).unwrap_or(0);

        let cover_ext = match (&record.cover_bytes, &record.cover_ext) {
            (Some(bytes), Some(ext)) => {
                let cover_path = lib_dir.join("covers").join(format!("{id}.{ext}"));
                if fs::write(&cover_path, bytes).is_ok() {
                    Some(ext.clone())
                } else {
                    None
                }
            }
            _ => None,
        };

        let now = Utc::now().to_rfc3339();
        let tags_json = serde_json::to_string(&record.tags).unwrap_or_else(|_| "[]".to_string());
        let custom_json = "{}";

        conn.execute(
            "INSERT INTO books (id, title, authors, publisher, language, description, pub_year, tags, word_count, custom_fields, series, series_index, collection, percent_read, file_size, cover_ext, added_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![
                id,
                record.title,
                record.authors,
                record.publisher,
                record.language,
                record.description,
                record.pub_year,
                tags_json,
                record.word_count.map(|w| w as i64),
                custom_json,
                record.series,
                record.series_index,
                record.collection,
                record.percent_read,
                file_size as i64,
                cover_ext,
                now,
                now
            ],
        )
        .map_err(|e| AppError::Database(format!("Error saving book in database: {e}")))?;

        self.read_book_by_id(&conn, &lib_dir, &id)
    }

    fn update_book(&self, profile: &str, update: &BookUpdate) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        let pct = update.percent_read.clamp(0, 100);
        let col = if update.collection.trim().is_empty() {
            "Unsorted"
        } else {
            update.collection.trim()
        };
        let series = update.series.clone().filter(|s| !s.trim().is_empty());
        let series_idx = if series.is_some() {
            update.series_index
        } else {
            None
        };
        let tags = normalize_tags(&update.tags);
        let tags_json = serde_json::to_string(&tags).unwrap_or_else(|_| "[]".to_string());
        let custom = normalize_custom_fields(&update.custom_fields);
        let custom_json = serde_json::to_string(&custom).unwrap_or_else(|_| "{}".to_string());
        let pub_year = update.pub_year.filter(|y| (1000..=2100).contains(y));

        conn.execute(
            "UPDATE books SET title = ?1, authors = ?2, publisher = ?3, language = ?4, description = ?5, pub_year = ?6, tags = ?7, custom_fields = ?8, collection = ?9, percent_read = ?10, series = ?11, series_index = ?12, updated_at = ?13 WHERE id = ?14",
            params![
                update.title.trim(),
                update.authors.trim(),
                update.publisher.clone().filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()),
                update.language.clone().filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()),
                update.description.clone().filter(|s| !s.trim().is_empty()).map(|s| s.trim().to_string()),
                pub_year,
                tags_json,
                custom_json,
                col,
                pct,
                series,
                series_idx,
                now,
                update.id
            ],
        )
        .map_err(|e| AppError::Database(format!("Error updating book: {e}")))?;

        let _ = conn.execute(
            "INSERT OR IGNORE INTO collections (name, created_at) VALUES (?1, ?2)",
            params![col, now],
        );

        self.read_book_by_id(&conn, &lib_dir, &update.id)
    }

    fn update_book_cover_from_file(
        &self,
        profile: &str,
        id: &str,
        image_path: &Path,
    ) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let img = ImageReader::open(image_path)
            .map_err(|e| AppError::Io(format!("Could not open image: {e}")))?
            .decode()
            .map_err(|e| AppError::Validation(format!("Unsupported image format: {e}")))?;

        let resized = img.resize(600, 900, FilterType::Lanczos3);
        for old_ext in ["jpg", "png", "webp"] {
            let old = lib_dir.join("covers").join(format!("{id}.{old_ext}"));
            if old.exists() {
                let _ = fs::remove_file(old);
            }
        }

        let dst = lib_dir.join("covers").join(format!("{id}.jpg"));
        resized
            .save_with_format(&dst, image::ImageFormat::Jpeg)
            .map_err(|e| AppError::Io(format!("Failed to save cover: {e}")))?;

        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE books SET cover_ext = 'jpg', updated_at = ?1 WHERE id = ?2",
            params![now, id],
        )
        .map_err(|e| AppError::Database(format!("Error updating cover_ext: {e}")))?;

        self.read_book_by_id(&conn, &lib_dir, id)
    }

    fn update_book_file_size(&self, profile: &str, id: &str, file_size: u64) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE books SET file_size = ?1, updated_at = ?2 WHERE id = ?3",
            params![file_size as i64, now, id],
        )
        .map_err(|e| AppError::Database(format!("Failed to update file size: {e}")))?;
        self.read_book_by_id(&conn, &lib_dir, id)
    }

    fn update_book_word_count(&self, profile: &str, id: &str, word_count: u64) -> AppResult<Book> {
        let (conn, lib_dir) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE books SET word_count = ?1, updated_at = ?2 WHERE id = ?3",
            params![word_count as i64, now, id],
        )
        .map_err(|e| AppError::Database(format!("Failed to update word count: {e}")))?;
        self.read_book_by_id(&conn, &lib_dir, id)
    }

    fn update_book_progress(&self, profile: &str, id: &str, pct: i32) -> AppResult<()> {
        let (conn, _) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "UPDATE books SET percent_read = ?1, updated_at = ?2 WHERE id = ?3",
            params![pct.clamp(0, 100), now, id],
        )
        .map_err(|e| AppError::Database(format!("Failed to update book progress: {e}")))?;
        Ok(())
    }

    fn update_book_progress_if_higher(
        &self,
        profile: &str,
        title_norm: &str,
        pct: i32,
    ) -> AppResult<bool> {
        let (conn, _) = self.open_db(profile)?;
        let clamped = pct.clamp(0, 100);
        let rows: Vec<(String, String, i32)> = conn
            .prepare("SELECT id, title, percent_read FROM books")
            .map_err(|e| AppError::Database(e.to_string()))?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .map_err(|e| AppError::Database(e.to_string()))?
            .filter_map(|x| x.ok())
            .collect();

        let now = Utc::now().to_rfc3339();
        let mut updated = false;
        for (id, title, current) in rows {
            if norm_key(&title) == title_norm && clamped > current {
                if conn
                    .execute(
                        "UPDATE books SET percent_read = ?1, updated_at = ?2 WHERE id = ?3",
                        params![clamped, now, id],
                    )
                    .is_ok()
                {
                    updated = true;
                }
            }
        }
        Ok(updated)
    }

    fn delete_book(&self, profile: &str, id: &str) -> AppResult<()> {
        let (conn, lib_dir) = self.open_db(profile)?;
        conn.execute("DELETE FROM books WHERE id = ?1", [id])
            .map_err(|e| AppError::Database(format!("Error deleting book: {e}")))?;
        let book_dir = lib_dir.join("books").join(id);
        if book_dir.exists() {
            let _ = fs::remove_dir_all(&book_dir);
        }
        for ext in ["jpg", "png", "webp"] {
            let cp = lib_dir.join("covers").join(format!("{id}.{ext}"));
            if cp.exists() {
                let _ = fs::remove_file(cp);
            }
        }
        Ok(())
    }

    fn bulk_update_books(&self, profile: &str, req: &BulkBookUpdate) -> AppResult<usize> {
        let (conn, _) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        let mut updated = 0usize;
        if let Some(ref col) = req.collection {
            let clean = col.trim();
            if !clean.is_empty() {
                let _ = conn.execute(
                    "INSERT OR IGNORE INTO collections (name, created_at) VALUES (?1, ?2)",
                    params![clean, now],
                );
            }
        }
        for id in &req.ids {
            let mut touched = false;
            if let Some(ref col) = req.collection {
                let clean = col.trim();
                if !clean.is_empty() {
                    let n = conn
                        .execute(
                            "UPDATE books SET collection = ?1, updated_at = ?2 WHERE id = ?3",
                            params![clean, now, id],
                        )
                        .map_err(|e| AppError::Database(e.to_string()))?;
                    if n > 0 {
                        touched = true;
                    }
                }
            }
            if let Some(pct) = req.percent_read {
                let n = conn
                    .execute(
                        "UPDATE books SET percent_read = ?1, updated_at = ?2 WHERE id = ?3",
                        params![pct.clamp(0, 100), now, id],
                    )
                    .map_err(|e| AppError::Database(e.to_string()))?;
                if n > 0 {
                    touched = true;
                }
            }
            if touched {
                updated += 1;
            }
        }
        Ok(updated)
    }

    fn create_collection(&self, profile: &str, name: &str) -> AppResult<()> {
        let (conn, _) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        conn.execute(
            "INSERT OR IGNORE INTO collections (name, created_at) VALUES (?1, ?2)",
            params![name, now],
        )
        .map_err(|e| AppError::Database(format!("Failed to create collection: {e}")))?;
        Ok(())
    }

    fn delete_collection(&self, profile: &str, name: &str) -> AppResult<()> {
        let (conn, _) = self.open_db(profile)?;
        let now = Utc::now().to_rfc3339();
        conn.execute("DELETE FROM collections WHERE name = ?1", [name])
            .map_err(|e| AppError::Database(format!("Failed to delete collection: {e}")))?;
        conn.execute(
            "UPDATE books SET collection = 'Unsorted', updated_at = ?1 WHERE collection = ?2",
            params![now, name],
        )
        .map_err(|e| AppError::Database(format!("Failed to reassign books: {e}")))?;
        Ok(())
    }

    fn list_book_ids(&self, profile: &str) -> AppResult<Vec<String>> {
        let (conn, _) = self.open_db(profile)?;
        let ids = conn
            .prepare("SELECT id FROM books")
            .map_err(|e| AppError::Database(e.to_string()))?
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| AppError::Database(e.to_string()))?
            .filter_map(|x| x.ok())
            .collect();
        Ok(ids)
    }

    fn book_epub_path(&self, profile: &str, id: &str) -> AppResult<PathBuf> {
        self.layout.book_epub_path(profile, id)
    }

    fn book_cover_jpeg_bytes(&self, profile: &str, id: &str) -> Option<Vec<u8>> {
        let lib_dir = self.layout.profile_dir(profile).ok()?;
        for ext in ["jpg", "png", "webp"] {
            let p = lib_dir.join("covers").join(format!("{id}.{ext}"));
            if !p.exists() {
                continue;
            }
            if ext == "jpg" {
                if let Ok(bytes) = fs::read(&p) {
                    return Some(bytes);
                }
            } else if let Ok(img) = ImageReader::open(&p).and_then(|r| Ok(r.decode())) {
                if let Ok(decoded) = img {
                    let mut buf = Cursor::new(Vec::new());
                    if decoded.write_to(&mut buf, image::ImageFormat::Jpeg).is_ok() {
                        return Some(buf.into_inner());
                    }
                }
            }
        }
        None
    }

    fn library_dir(&self, profile: &str) -> AppResult<PathBuf> {
        self.layout.profile_dir(profile)
    }

    fn export_catalog_csv(&self, profile: &str, dest_dir: &Path) -> AppResult<String> {
        fs::create_dir_all(dest_dir)
            .map_err(|e| AppError::Io(format!("Could not create destination folder: {e}")))?;
        let (conn, _) = self.open_db(profile)?;
        let csv = build_catalog_csv(&conn)?;
        let slug = profile.to_lowercase().replace(' ', "_");
        let csv_path = dest_dir.join(format!("lekt_catalog_{slug}.csv"));
        fs::write(&csv_path, csv.as_bytes())
            .map_err(|e| AppError::Io(format!("Error writing CSV: {e}")))?;
        Ok(csv_path.to_string_lossy().into_owned())
    }

    fn backup_library(&self, profile: &str, dest_dir: &Path) -> AppResult<BackupResult> {
        let (conn, lib_dir) = self.open_db(profile)?;
        fs::create_dir_all(dest_dir)
            .map_err(|e| AppError::Io(format!("Could not create backup folder: {e}")))?;

        let slug = profile.to_lowercase().replace(' ', "_");
        let lib_dest = dest_dir.join(format!("Lekt_{profile}"));
        fs::create_dir_all(&lib_dest)
            .map_err(|e| AppError::Io(format!("Error creating mirror folder: {e}")))?;

        let mut files_copied = 0usize;
        for entry in WalkDir::new(&lib_dir).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            let rel = path
                .strip_prefix(&lib_dir)
                .map_err(|e| AppError::Io(e.to_string()))?;
            let target = lib_dest.join(rel);
            if entry.file_type().is_dir() {
                fs::create_dir_all(&target).map_err(|e| AppError::Io(e.to_string()))?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent).map_err(|e| AppError::Io(e.to_string()))?;
                }
                fs::copy(path, &target)
                    .map_err(|e| AppError::Io(format!("Error copying {path:?}: {e}")))?;
                files_copied += 1;
            }
        }

        let csv = build_catalog_csv(&conn)?;
        let csv_path = dest_dir.join(format!("lekt_catalog_{slug}.csv"));
        fs::write(&csv_path, csv.as_bytes())
            .map_err(|e| AppError::Io(format!("Error writing CSV: {e}")))?;

        let ts = Utc::now().to_rfc3339();
        let dest_str = dest_dir.to_string_lossy().into_owned();
        let _ = set_setting(&conn, "last_backup_dir", &dest_str);
        let _ = set_setting(&conn, "last_backup_at", &ts);

        Ok(BackupResult {
            dest_dir: dest_str,
            files_copied,
            csv_path: csv_path.to_string_lossy().into_owned(),
            timestamp: ts,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_utf8_csv_with_bom_and_escaping() {
        let conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();
        conn.execute(
            "INSERT INTO books (id, title, authors, collection, percent_read, file_size, series, added_at, updated_at)
             VALUES ('1', 'Rebelión en la granja', 'George Orwell', 'Library', 100, 1234, 'Classics \"Top\"', 'now', 'now')",
            [],
        )
        .unwrap();
        let csv = build_catalog_csv(&conn).unwrap();
        assert!(csv.starts_with('\u{feff}'));
        assert!(csv.contains(
            "\"Rebelión en la granja\",\"George Orwell\",\"Library\",100,\"Classics \"\"Top\"\"\""
        ));
    }
}
