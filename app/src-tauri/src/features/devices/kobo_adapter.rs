use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OpenFlags};
use uuid::Uuid;
use walkdir::WalkDir;

use crate::features::devices::models::{
    DbBackupItem, KoboDeviceInfo, KoboHealthReport, RepairResult, RestoreResult, SyncResult,
};
use crate::features::devices::ports::KoboDeviceGateway;
use crate::features::library::models::Book;
use crate::shared::epub::ports::EpubEngine;
use crate::shared::error::{AppError, AppResult};
use crate::shared::paths::StorageLayout;
use crate::shared::text::{norm_key, sanitize_filename};

fn model_info(model_id: &str) -> (&'static str, u32, u32) {
    let suffix = model_id.rsplit('-').next().unwrap_or(model_id);
    match suffix {
        "000000000393" => ("Kobo Clara Colour", 1072, 1448),
        "000000000395" => ("Kobo Clara BW", 1072, 1448),
        "000000000386" => ("Kobo Clara 2E", 1072, 1448),
        "000000000376" => ("Kobo Clara HD", 1072, 1448),
        "000000000390" => ("Kobo Libra Colour", 1264, 1680),
        "000000000388" => ("Kobo Libra 2", 1264, 1680),
        "000000000384" => ("Kobo Libra H2O", 1264, 1680),
        "000000000383" => ("Kobo Sage", 1440, 1920),
        "000000000389" => ("Kobo Elipsa 2E", 1404, 1872),
        "000000000387" => ("Kobo Elipsa", 1404, 1872),
        "000000000377" => ("Kobo Forma", 1440, 1920),
        "000000000374" => ("Kobo Aura H2O Ed. 2", 1080, 1440),
        _ => ("Kobo eReader", 1072, 1448),
    }
}

fn read_version_file(mount: &Path) -> (String, String, String) {
    let vpath = mount.join(".kobo").join("version");
    let raw = fs::read_to_string(vpath).unwrap_or_default();
    let parts: Vec<&str> = raw.trim().split(',').collect();
    let serial = parts.first().copied().unwrap_or("Unknown").to_string();
    let firmware = parts.get(2).copied().unwrap_or("?").to_string();
    let model_id = parts.get(5).copied().unwrap_or("").to_string();
    (serial, firmware, model_id)
}

pub fn rebuild_kobo_sqlite(src: &Path, dst: &Path) -> AppResult<bool> {
    let src_conn = Connection::open_with_flags(src, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| AppError::Database(format!("Could not open source DB: {e}")))?;

    if dst.exists() {
        let _ = fs::remove_file(dst);
    }
    let dst_conn = Connection::open(dst)
        .map_err(|e| AppError::Database(format!("Could not create rebuilt DB: {e}")))?;
    dst_conn
        .execute_batch(
            "PRAGMA page_size = 1024; PRAGMA journal_mode = DELETE; PRAGMA foreign_keys = OFF;",
        )
        .map_err(|e| AppError::Database(format!("Failed setting PRAGMAs: {e}")))?;

    let mut tables: Vec<(String, String)> = Vec::new();
    {
        let mut stmt = src_conn
            .prepare("SELECT name, sql FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND sql IS NOT NULL")
            .map_err(|e| AppError::Database(format!("Error reading schema: {e}")))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| AppError::Database(format!("Error iterating schema: {e}")))?;
        for r in rows.flatten() {
            tables.push(r);
        }
    }

    let mut preserved_user = false;
    for (tname, ddl) in &tables {
        dst_conn
            .execute_batch(ddl)
            .map_err(|e| AppError::Database(format!("Error creating table {tname}: {e}")))?;

        let cols: Vec<String> = {
            let mut s = src_conn
                .prepare(&format!("PRAGMA table_info(\"{tname}\")"))
                .map_err(|e| AppError::Database(e.to_string()))?;
            let collected = s
                .query_map([], |r| r.get::<_, String>(1))
                .map_err(|e| AppError::Database(e.to_string()))?
                .filter_map(|x| x.ok())
                .collect();
            collected
        };
        if cols.is_empty() {
            continue;
        }

        if tname == "user" {
            let mut valid_cols = Vec::new();
            let mut vals: Vec<rusqlite::types::Value> = Vec::new();
            for col in &cols {
                let q = format!("SELECT \"{col}\" FROM \"user\" LIMIT 1");
                if let Ok(v) = src_conn.query_row(&q, [], |r| r.get::<_, rusqlite::types::Value>(0))
                {
                    valid_cols.push(format!("\"{col}\""));
                    vals.push(v);
                }
            }
            if !valid_cols.is_empty() {
                let ph = vec!["?"; valid_cols.len()].join(", ");
                let ins = format!(
                    "INSERT INTO \"user\" ({}) VALUES ({ph})",
                    valid_cols.join(", ")
                );
                let refs: Vec<&dyn rusqlite::ToSql> =
                    vals.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
                if dst_conn.execute(&ins, refs.as_slice()).is_ok() {
                    preserved_user = true;
                }
            }
            continue;
        }

        let col_list = cols
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        let ph = vec!["?"; cols.len()].join(", ");
        let ins_sql = format!("INSERT OR IGNORE INTO \"{tname}\" ({col_list}) VALUES ({ph})");
        let sel_sql = format!("SELECT {col_list} FROM \"{tname}\"");

        if let Ok(mut sel) = src_conn.prepare(&sel_sql) {
            let tx = dst_conn
                .unchecked_transaction()
                .map_err(|e| AppError::Database(e.to_string()))?;
            if let Ok(mut ins) = tx.prepare(&ins_sql) {
                if let Ok(mut rows) = sel.query([]) {
                    while let Ok(Some(row)) = rows.next() {
                        let mut vals: Vec<rusqlite::types::Value> = Vec::with_capacity(cols.len());
                        let mut ok = true;
                        for idx in 0..cols.len() {
                            match row.get::<_, rusqlite::types::Value>(idx) {
                                Ok(v) => vals.push(v),
                                Err(_) => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if ok {
                            let refs: Vec<&dyn rusqlite::ToSql> =
                                vals.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
                            let _ = ins.execute(refs.as_slice());
                        }
                    }
                }
            }
            let _ = tx.commit();
        }
    }

    if let Ok(mut stmt) = src_conn.prepare(
        "SELECT sql FROM sqlite_master WHERE type = 'index' AND name NOT LIKE 'sqlite_%' AND sql IS NOT NULL",
    ) {
        if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(0)) {
            for idx_sql in rows.flatten() {
                let _ = dst_conn.execute_batch(&idx_sql);
            }
        }
    }

    let ic: String = dst_conn
        .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
        .unwrap_or_default();
    if !ic.eq_ignore_ascii_case("ok") {
        return Err(AppError::Database(format!(
            "Rebuilt database failed integrity_check: {ic}"
        )));
    }
    Ok(preserved_user)
}

fn ensure_shelf(conn: &Connection, name: &str, now: &str) {
    let exists: i64 = conn
        .query_row("SELECT count(*) FROM Shelf WHERE Name = ?1", [name], |r| {
            r.get(0)
        })
        .unwrap_or(0);
    if exists == 0 {
        let id = Uuid::new_v4().to_string();
        let _ = conn.execute(
            "INSERT INTO Shelf (CreationDate, Id, InternalName, LastModified, Name, Type, _IsDeleted, _IsVisible, _IsSynced)
             VALUES (?1, ?2, ?3, ?1, ?3, 'UserTag', 'false', 'true', 'false')",
            params![now, id, name],
        );
    } else {
        let _ = conn.execute(
            "UPDATE Shelf SET _IsDeleted = 'false', LastModified = ?1 WHERE Name = ?2",
            params![now, name],
        );
    }
}

pub struct KoboSqliteAdapter {
    layout: StorageLayout,
    epub: Arc<dyn EpubEngine>,
}

impl KoboSqliteAdapter {
    pub fn new(layout: StorageLayout, epub: Arc<dyn EpubEngine>) -> Self {
        Self { layout, epub }
    }
}

impl KoboDeviceGateway for KoboSqliteAdapter {
    fn backups_dir(&self) -> AppResult<PathBuf> {
        self.layout.kobo_db_backups_dir()
    }

    fn list_backups(&self) -> AppResult<Vec<DbBackupItem>> {
        let dir = self.layout.kobo_db_backups_dir()?;
        let mut items = Vec::new();
        if let Ok(entries) = fs::read_dir(&dir) {
            for e in entries.filter_map(|x| x.ok()) {
                let path = e.path();
                if path.extension().and_then(|s| s.to_str()) == Some("sqlite") {
                    let meta = e.metadata().ok();
                    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                    let created_at = meta
                        .and_then(|m| m.modified().ok())
                        .map(|t| DateTime::<Utc>::from(t).to_rfc3339())
                        .unwrap_or_default();
                    items.push(DbBackupItem {
                        name: e.file_name().to_string_lossy().into_owned(),
                        path: path.to_string_lossy().into_owned(),
                        size_bytes,
                        created_at,
                    });
                }
            }
        }
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(items)
    }

    fn detect_at(&self, mount: &Path, space: (u64, u64)) -> AppResult<KoboDeviceInfo> {
        let mount_str = mount.to_string_lossy().into_owned();
        let (serial, firmware, model_id) = read_version_file(mount);
        let (model_name, screen_width, screen_height) = model_info(&model_id);
        let health = self.check_health(mount)?;
        let last_db_backup = self
            .list_backups()
            .ok()
            .and_then(|list| list.first().map(|b| b.name.clone()));

        Ok(KoboDeviceInfo {
            mount_path: mount_str,
            model_name: model_name.to_string(),
            model_id,
            screen_width,
            screen_height,
            serial,
            firmware,
            free_bytes: space.0,
            total_bytes: space.1,
            health,
            last_db_backup,
        })
    }

    fn check_health(&self, mount: &Path) -> AppResult<KoboHealthReport> {
        let db_path = mount.join(".kobo").join("KoboReader.sqlite");
        if !db_path.exists() {
            return Err(AppError::NotFound(
                "KoboReader.sqlite not found on device.".into(),
            ));
        }
        let conn = match Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY) {
            Ok(c) => c,
            Err(e) => {
                return Ok(KoboHealthReport {
                    integrity_ok: false,
                    integrity_messages: vec![e.to_string()],
                    page_size: 0,
                    sideloaded_books: 0,
                    active_shelves: 0,
                    highlight_count: 0,
                })
            }
        };

        let mut integrity_messages = Vec::new();
        let integrity_ok = match conn.prepare("PRAGMA integrity_check(10);") {
            Ok(mut stmt) => {
                let rows = stmt
                    .query_map([], |r| r.get::<_, String>(0))
                    .ok()
                    .map(|it| it.filter_map(|x| x.ok()).collect::<Vec<_>>())
                    .unwrap_or_default();
                let ok = rows.len() == 1 && rows[0].eq_ignore_ascii_case("ok");
                integrity_messages = rows;
                ok
            }
            Err(e) => {
                integrity_messages.push(e.to_string());
                false
            }
        };

        let page_size: i64 = conn
            .query_row("PRAGMA page_size;", [], |r| r.get(0))
            .unwrap_or(0);
        let sideloaded_books: i64 = conn
            .query_row(
                "SELECT count(*) FROM content WHERE ContentType = '6' AND ContentID LIKE 'file://%'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let active_shelves: i64 = conn
            .query_row(
                "SELECT count(*) FROM Shelf WHERE _IsDeleted = 'false' OR _IsDeleted IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let highlight_count: i64 = conn
            .query_row(
                "SELECT count(*) FROM Bookmark WHERE Text IS NOT NULL AND trim(Text) != ''",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);

        Ok(KoboHealthReport {
            integrity_ok,
            integrity_messages,
            page_size,
            sideloaded_books,
            active_shelves,
            highlight_count,
        })
    }

    fn backup_db(&self, mount: &Path) -> AppResult<String> {
        let src = mount.join(".kobo").join("KoboReader.sqlite");
        if !src.exists() {
            return Err(AppError::NotFound("KoboReader.sqlite not found.".into()));
        }
        let dir = self.layout.kobo_db_backups_dir()?;
        let stamp = Utc::now().format("%Y%m%d-%H%M%S");
        let dst = dir.join(format!("KoboReader-{stamp}.sqlite"));
        fs::copy(&src, &dst)
            .map_err(|e| AppError::Io(format!("Failed backing up KoboReader.sqlite: {e}")))?;

        if let Ok(entries) = fs::read_dir(&dir) {
            let mut files: Vec<_> = entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("sqlite"))
                .collect();
            files.sort_by_key(|e| e.metadata().and_then(|m| m.modified()).ok());
            while files.len() > 10 {
                let oldest = files.remove(0);
                let _ = fs::remove_file(oldest.path());
            }
        }

        Ok(dst.to_string_lossy().into_owned())
    }

    fn repair_db(&self, mount: &Path) -> AppResult<RepairResult> {
        let backup_path = self.backup_db(mount)?;
        let kobo_db = mount.join(".kobo").join("KoboReader.sqlite");
        let tmp_rebuilt =
            std::env::temp_dir().join(format!("kobo_rebuilt_{}.sqlite", Uuid::new_v4()));

        let preserved_user = rebuild_kobo_sqlite(Path::new(&backup_path), &tmp_rebuilt)?;

        let check_conn = Connection::open_with_flags(&tmp_rebuilt, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| AppError::Database(e.to_string()))?;
        let ic: String = check_conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .unwrap_or_default();
        let page_size: i64 = check_conn
            .query_row("PRAGMA page_size;", [], |r| r.get(0))
            .unwrap_or(0);
        drop(check_conn);

        if !ic.eq_ignore_ascii_case("ok") {
            let _ = fs::remove_file(&tmp_rebuilt);
            return Err(AppError::Database(
                "Final integrity check failed; Kobo was not modified.".into(),
            ));
        }

        fs::copy(&tmp_rebuilt, &kobo_db)
            .map_err(|e| AppError::Io(format!("Failed writing repaired database: {e}")))?;
        let _ = fs::remove_file(&tmp_rebuilt);

        Ok(RepairResult {
            backup_path,
            integrity_ok: true,
            page_size,
            preserved_user,
            message: if preserved_user {
                "Database repaired (page_size=1024) preserving user session.".into()
            } else {
                "Database repaired (page_size=1024).".into()
            },
        })
    }

    fn send_book(&self, mount: &Path, book: &Book, src_epub: &Path) -> AppResult<String> {
        if !src_epub.exists() {
            return Err(AppError::NotFound(format!(
                "EPUB file not found for '{}'",
                book.title
            )));
        }
        let author_dir = sanitize_filename(book.authors.split(',').next().unwrap_or("Author"));
        let fname = format!(
            "{} - {}.kepub.epub",
            sanitize_filename(&book.title),
            sanitize_filename(&book.authors)
        );
        let dst_kepub = mount.join("Lekt").join(author_dir).join(fname);
        self.epub.to_kepub(src_epub, &dst_kepub)?;
        Ok(dst_kepub.to_string_lossy().into_owned())
    }

    fn sync_library(
        &self,
        mount: &Path,
        books: &[(Book, PathBuf)],
    ) -> AppResult<(SyncResult, Vec<(String, i32)>)> {
        let backup_path = self.backup_db(mount)?;
        let mut warnings = Vec::new();

        let mut existing_files: HashSet<String> = HashSet::new();
        for entry in WalkDir::new(mount)
            .max_depth(3)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if let Some(name) = entry.path().file_name().and_then(|n| n.to_str()) {
                if name.to_lowercase().ends_with(".kepub.epub") {
                    existing_files.insert(norm_key(name));
                }
            }
        }

        let mut sent_books = 0usize;
        let out_root = mount.join("Lekt");
        for (book, src_epub) in books {
            let author_dir = sanitize_filename(book.authors.split(',').next().unwrap_or("Author"));
            let fname = format!(
                "{} - {}.kepub.epub",
                sanitize_filename(&book.title),
                sanitize_filename(&book.authors)
            );
            let expected_norm = norm_key(&fname);
            let title_prefix = norm_key(&sanitize_filename(&book.title));

            let already_on_kobo = existing_files.contains(&expected_norm)
                || (title_prefix.len() > 4
                    && existing_files.iter().any(|f| f.starts_with(&title_prefix)));

            if already_on_kobo {
                continue;
            }

            if !src_epub.exists() {
                warnings.push(format!("EPUB missing for '{}'", book.title));
                continue;
            }

            let dst_kepub = out_root.join(author_dir).join(fname);
            match self.epub.to_kepub(src_epub, &dst_kepub) {
                Ok(()) => sent_books += 1,
                Err(e) => warnings.push(format!("Could not convert '{}': {e}", book.title)),
            }
        }

        let kobo_db_path = mount.join(".kobo").join("KoboReader.sqlite");
        let kobo_conn = Connection::open(&kobo_db_path)
            .map_err(|e| AppError::Database(format!("Error opening KoboReader.sqlite: {e}")))?;

        let mut kobo_map: HashMap<String, (String, i32, i32)> = HashMap::new();
        if let Ok(mut s) = kobo_conn.prepare(
            "SELECT ContentID, Title, ReadStatus, ___PercentRead FROM content WHERE ContentType = '6' AND ContentID LIKE 'file://%'",
        ) {
            if let Ok(rows) = s.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1).unwrap_or_default(),
                    r.get::<_, i32>(2).unwrap_or(0),
                    r.get::<_, i32>(3).unwrap_or(0),
                ))
            }) {
                for r in rows.flatten() {
                    kobo_map.insert(norm_key(&r.1), (r.0, r.2, r.3));
                }
            }
        }

        let now = Utc::now().to_rfc3339();
        let mut updated_collections = 0usize;
        let mut progress_updates: Vec<(String, i32)> = Vec::new();
        let mut managed_shelves: HashSet<String> = HashSet::new();

        for (book, _) in books {
            if let Some((content_id, read_status, kobo_pct)) = kobo_map.get(&norm_key(&book.title))
            {
                if let Some(series_name) = book.series.as_deref().filter(|s| !s.trim().is_empty()) {
                    let series_num = book.series_index.map(|n| {
                        if (n - n.round()).abs() < 0.001 {
                            format!("{}", n.round() as i64)
                        } else {
                            format!("{n}")
                        }
                    });
                    let _ = kobo_conn.execute(
                        "UPDATE content SET Series = ?1, SeriesNumber = ?2, SeriesID = ?1 WHERE ContentID = ?3",
                        params![series_name.trim(), series_num, content_id],
                    );
                }
                let effective_pct = if *read_status == 2 {
                    100
                } else {
                    (*kobo_pct).clamp(0, 100)
                };

                if effective_pct > book.percent_read {
                    progress_updates.push((book.id.clone(), effective_pct));
                }

                let col = book.collection.trim();
                if !col.is_empty() {
                    managed_shelves.insert(col.to_string());
                    ensure_shelf(&kobo_conn, col, &now);
                    let _ = kobo_conn.execute(
                        "UPDATE ShelfContent SET _IsDeleted = 'true', DateModified = ?1 WHERE ContentId = ?2 AND ShelfName != ?3",
                        params![now, content_id, col],
                    );
                    let _ = kobo_conn.execute(
                        "INSERT INTO ShelfContent (ShelfName, ContentId, DateModified, _IsDeleted, _IsSynced)
                         VALUES (?1, ?2, ?3, 'false', 'false')
                         ON CONFLICT(ShelfName, ContentId) DO UPDATE SET _IsDeleted = 'false', DateModified = excluded.DateModified",
                        params![col, content_id, now],
                    );
                    updated_collections += 1;
                }
            }
        }

        if let Ok(mut s) =
            kobo_conn.prepare("SELECT Name FROM Shelf WHERE _IsDeleted = 'false' OR _IsDeleted IS NULL")
        {
            let shelf_names: Vec<String> = s
                .query_map([], |r| r.get(0))
                .ok()
                .map(|it| it.filter_map(|x| x.ok()).collect())
                .unwrap_or_default();
            for sname in shelf_names {
                let count: i64 = kobo_conn
                    .query_row(
                        "SELECT count(*) FROM ShelfContent WHERE ShelfName = ?1 AND (_IsDeleted = 'false' OR _IsDeleted IS NULL)",
                        [&sname],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                if count == 0 && !managed_shelves.contains(&sname) {
                    let _ = kobo_conn.execute(
                        "UPDATE Shelf SET _IsDeleted = 'true', LastModified = ?1 WHERE Name = ?2",
                        params![now, sname],
                    );
                }
            }
        }

        if sent_books > 0 {
            warnings.push(format!(
                "Sent {sent_books} new book(s). Safely eject the Kobo so it indexes them, then reconnect to apply collections."
            ));
        }

        let pulled_progress = progress_updates.len();
        Ok((
            SyncResult {
                backup_path,
                sent_books,
                updated_collections,
                pulled_progress,
                warnings,
            },
            progress_updates,
        ))
    }

    fn restore_progress(
        &self,
        mount: &Path,
        local_progress: &[(String, i32)],
    ) -> AppResult<RestoreResult> {
        let backup_path = self.backup_db(mount)?;
        let kobo_db_path = mount.join(".kobo").join("KoboReader.sqlite");
        let kobo_conn = Connection::open(&kobo_db_path)
            .map_err(|e| AppError::Database(format!("Error opening KoboReader.sqlite: {e}")))?;

        let mut kobo_titles: HashMap<String, String> = HashMap::new();
        if let Ok(mut s) = kobo_conn.prepare(
            "SELECT ContentID, Title FROM content WHERE ContentType = '6' AND ContentID LIKE 'file://%'",
        ) {
            if let Ok(rows) = s.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1).unwrap_or_default(),
                ))
            }) {
                for (cid, t) in rows.flatten() {
                    kobo_titles.insert(norm_key(&t), cid);
                }
            }
        }

        let now = Utc::now().to_rfc3339();
        let mut restored_books = 0usize;
        let mut skipped_books = 0usize;

        for (title, pct) in local_progress {
            if let Some(cid) = kobo_titles.get(&norm_key(title)) {
                let status = if *pct >= 100 { 2 } else { 1 };
                let res = kobo_conn.execute(
                    "UPDATE content SET ReadStatus = ?1, ___PercentRead = ?2, DateLastRead = ?3 WHERE ContentID = ?4",
                    params![status, (*pct).clamp(0, 100), now, cid],
                );
                if res.is_ok() {
                    restored_books += 1;
                } else {
                    skipped_books += 1;
                }
            } else {
                skipped_books += 1;
            }
        }

        Ok(RestoreResult {
            backup_path,
            restored_books,
            skipped_books,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuild_kobo_sqlite_sets_page_size_1024_and_preserves_user() {
        let src = std::env::temp_dir().join(format!("kobo_src_{}.sqlite", Uuid::new_v4()));
        let dst = std::env::temp_dir().join(format!("kobo_dst_{}.sqlite", Uuid::new_v4()));
        {
            let c = Connection::open(&src).unwrap();
            c.execute_batch(
                "PRAGMA page_size = 4096;
                 CREATE TABLE user (UserID TEXT PRIMARY KEY, UserEmail TEXT);
                 INSERT INTO user VALUES ('u1', 'test@example.com');
                 CREATE TABLE content (ContentID TEXT, Title TEXT);
                 INSERT INTO content VALUES ('b1', 'Test Book');",
            )
            .unwrap();
        }

        let preserved = rebuild_kobo_sqlite(&src, &dst).unwrap();
        assert!(preserved);

        let c2 = Connection::open(&dst).unwrap();
        let ps: i64 = c2.query_row("PRAGMA page_size;", [], |r| r.get(0)).unwrap();
        let ic: String = c2
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .unwrap();
        let email: String = c2
            .query_row("SELECT UserEmail FROM user LIMIT 1", [], |r| r.get(0))
            .unwrap();
        drop(c2);

        let _ = fs::remove_file(&src);
        let _ = fs::remove_file(&dst);

        assert_eq!(ps, 1024);
        assert_eq!(ic, "ok");
        assert_eq!(email, "test@example.com");
    }
}
