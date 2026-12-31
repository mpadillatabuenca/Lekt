use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::features::library::models::{
    BackupResult, Book, BookUpdate, BulkBookUpdate, BulkPolishResult, ImportResult,
    LibraryResponse, LibraryStats, NewBookRecord, OriginCount, PolishResult,
};
use crate::features::library::ports::{CalibreSource, LibraryRepository};
use crate::features::metadata::service::MetadataService;
use crate::features::profiles::service::ProfileService;
use crate::shared::epub::models::{EpubHealthReport, PolishMetadata};
use crate::shared::epub::ports::EpubEngine;
use crate::shared::error::{AppError, AppResult};

pub struct LibraryService {
    repo: Arc<dyn LibraryRepository>,
    profiles: Arc<ProfileService>,
    epub: Arc<dyn EpubEngine>,
    calibre: Arc<dyn CalibreSource>,
    metadata: Arc<MetadataService>,
}

impl LibraryService {
    pub fn new(
        repo: Arc<dyn LibraryRepository>,
        profiles: Arc<ProfileService>,
        epub: Arc<dyn EpubEngine>,
        calibre: Arc<dyn CalibreSource>,
        metadata: Arc<MetadataService>,
    ) -> Self {
        Self {
            repo,
            profiles,
            epub,
            calibre,
            metadata,
        }
    }

    pub fn active_profile(&self) -> AppResult<String> {
        self.profiles.active_profile()
    }

    pub fn get_library(&self) -> AppResult<LibraryResponse> {
        let active_profile = self.profiles.active_profile()?;
        let profiles = self.profiles.list_profile_names()?;
        let library_dir = self
            .repo
            .library_dir(&active_profile)?
            .to_string_lossy()
            .into_owned();
        let snap = self.repo.load_library(&active_profile)?;

        let mut col_counts: BTreeMap<String, usize> = BTreeMap::new();
        for name in snap.custom_collections {
            if !name.trim().is_empty() {
                col_counts.entry(name).or_insert(0);
            }
        }
        let (mut finished, mut reading, mut unread) = (0usize, 0usize, 0usize);
        for b in &snap.books {
            if !b.collection.trim().is_empty() {
                *col_counts.entry(b.collection.clone()).or_insert(0) += 1;
            }
            if b.percent_read >= 100 {
                finished += 1;
            } else if b.percent_read > 0 {
                reading += 1;
            } else {
                unread += 1;
            }
        }

        let collections: Vec<String> = col_counts.keys().cloned().collect();
        let mut origin_counts: Vec<OriginCount> = col_counts
            .into_iter()
            .map(|(name, count)| OriginCount { name, count })
            .collect();
        origin_counts.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.name.cmp(&b.name)));

        let stats = LibraryStats {
            total_books: snap.books.len(),
            finished_books: finished,
            reading_books: reading,
            unread_books: unread,
            collections,
            origin_counts,
        };

        Ok(LibraryResponse {
            books: snap.books,
            stats,
            library_dir,
            active_profile,
            profiles,
            last_backup_dir: snap.last_backup_dir,
            last_backup_at: snap.last_backup_at,
        })
    }

    pub fn get_book(&self, id: &str) -> AppResult<Book> {
        let profile = self.profiles.active_profile()?;
        self.repo.get_book(&profile, id)
    }

    pub fn book_epub_path(&self, id: &str) -> AppResult<PathBuf> {
        let profile = self.profiles.active_profile()?;
        self.repo.book_epub_path(&profile, id)
    }

    pub fn update_book_progress(&self, id: &str, pct: i32) -> AppResult<()> {
        let profile = self.profiles.active_profile()?;
        self.repo
            .update_book_progress(&profile, id, pct.clamp(0, 100))
    }

    pub fn update_book_progress_if_higher(&self, title_norm: &str, pct: i32) -> AppResult<bool> {
        let profile = self.profiles.active_profile()?;
        self.repo
            .update_book_progress_if_higher(&profile, title_norm, pct.clamp(0, 100))
    }

    #[allow(clippy::too_many_arguments)]
    fn import_single(
        &self,
        profile: &str,
        src_path: &Path,
        override_collection: Option<&str>,
        override_percent: Option<i32>,
        override_title: Option<&str>,
        override_authors: Option<&str>,
        override_series: Option<&str>,
        override_series_index: Option<f64>,
    ) -> AppResult<bool> {
        let meta = self.epub.parse(src_path)?;
        let title = override_title
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&meta.title)
            .trim()
            .to_string();
        let authors = override_authors
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&meta.authors)
            .trim()
            .to_string();

        if self
            .repo
            .book_exists_by_title_author(profile, &title, &authors)?
        {
            return Ok(false);
        }

        let collection = override_collection
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Unsorted")
            .trim()
            .to_string();
        let series = override_series
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .or(meta.series);
        let series_index = if series.is_some() {
            override_series_index.or(meta.series_index)
        } else {
            None
        };

        let record = NewBookRecord {
            title,
            authors,
            publisher: meta.publisher,
            language: meta.language,
            description: meta.description,
            pub_year: meta.pub_year,
            tags: meta.tags,
            word_count: meta.word_count,
            series,
            series_index,
            collection,
            percent_read: override_percent.unwrap_or(0).clamp(0, 100),
            cover_bytes: meta.cover_bytes,
            cover_ext: meta.cover_ext,
        };
        let _ = self.repo.insert_book(profile, &record, src_path)?;
        Ok(true)
    }

    pub fn import_epubs(&self, paths: Vec<String>) -> AppResult<ImportResult> {
        let profile = self.profiles.active_profile()?;
        let mut imported = 0;
        let mut skipped = 0;
        let mut errors = Vec::new();

        for p in paths {
            let path = Path::new(&p);
            match self.import_single(&profile, path, None, None, None, None, None, None) {
                Ok(true) => imported += 1,
                Ok(false) => skipped += 1,
                Err(e) => errors.push(format!("{}: {e}", path.display())),
            }
        }

        Ok(ImportResult {
            imported,
            skipped,
            errors,
        })
    }

    pub fn import_from_calibre(&self, calibre_dir: &str) -> AppResult<ImportResult> {
        let profile = self.profiles.active_profile()?;
        let records = self.calibre.read_calibre_books(Path::new(calibre_dir))?;

        let mut imported = 0;
        let mut skipped = 0;
        let mut errors = Vec::new();

        for rec in records {
            let Some(epub_path) = rec.epub_path else {
                skipped += 1;
                continue;
            };
            if !epub_path.exists() {
                errors.push(format!("{}: EPUB file not found", rec.title));
                continue;
            }
            match self.import_single(
                &profile,
                &epub_path,
                rec.collection.as_deref(),
                rec.percent_read,
                Some(&rec.title),
                rec.authors.as_deref(),
                rec.series.as_deref(),
                rec.series_index,
            ) {
                Ok(true) => imported += 1,
                Ok(false) => skipped += 1,
                Err(e) => errors.push(format!("{}: {e}", rec.title)),
            }
        }

        Ok(ImportResult {
            imported,
            skipped,
            errors,
        })
    }

    pub fn update_book(&self, update: BookUpdate) -> AppResult<Book> {
        if update.title.trim().is_empty() {
            return Err(AppError::Validation("Book title cannot be empty.".into()));
        }
        let profile = self.profiles.active_profile()?;
        self.repo.update_book(&profile, &update)
    }

    pub fn update_book_cover(&self, id: &str, image_path: &str) -> AppResult<Book> {
        let profile = self.profiles.active_profile()?;
        self.repo
            .update_book_cover_from_file(&profile, id, Path::new(image_path))
    }

    pub fn delete_book(&self, id: &str) -> AppResult<()> {
        let profile = self.profiles.active_profile()?;
        self.repo.delete_book(&profile, id)
    }

    pub fn bulk_update_books(&self, req: BulkBookUpdate) -> AppResult<usize> {
        let profile = self.profiles.active_profile()?;
        self.repo.bulk_update_books(&profile, &req)
    }

    pub fn bulk_delete_books(&self, ids: Vec<String>) -> AppResult<usize> {
        let profile = self.profiles.active_profile()?;
        let mut deleted = 0usize;
        for id in ids {
            if self.repo.delete_book(&profile, &id).is_ok() {
                deleted += 1;
            }
        }
        Ok(deleted)
    }

    pub fn create_collection(&self, name: &str) -> AppResult<LibraryResponse> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation(
                "Collection name cannot be empty.".into(),
            ));
        }
        if trimmed.chars().count() > 60 {
            return Err(AppError::Validation(
                "Collection name is too long (max 60 characters).".into(),
            ));
        }
        let profile = self.profiles.active_profile()?;
        self.repo.create_collection(&profile, trimmed)?;
        self.get_library()
    }

    pub fn delete_collection(&self, name: &str) -> AppResult<LibraryResponse> {
        let profile = self.profiles.active_profile()?;
        self.repo.delete_collection(&profile, name.trim())?;
        self.get_library()
    }

    pub fn check_book_epub_health(&self, id: &str) -> AppResult<EpubHealthReport> {
        let profile = self.profiles.active_profile()?;
        let path = self.repo.book_epub_path(&profile, id)?;
        Ok(self.epub.check_health(&path))
    }

    pub fn apply_online_cover(&self, id: &str, cover_url: &str) -> AppResult<Book> {
        let tmp = self.metadata.download_cover_to_temp(cover_url)?;
        let res = self.update_book_cover(id, &tmp.to_string_lossy());
        let _ = fs::remove_file(&tmp);
        res
    }

    pub fn polish_book(&self, id: &str) -> AppResult<PolishResult> {
        let profile = self.profiles.active_profile()?;
        let book = self.repo.get_book(&profile, id)?;
        let epub_path = self.repo.book_epub_path(&profile, id)?;
        if !epub_path.exists() {
            return Err(AppError::NotFound("EPUB file not found.".into()));
        }

        let pmeta = PolishMetadata {
            title: book.title.clone(),
            authors: book.authors.clone(),
            publisher: book.publisher.clone(),
            language: book.language.clone(),
            description: book.description.clone(),
            pub_year: book.pub_year,
            tags: book.tags.clone(),
            series: book.series.clone(),
            series_index: book.series_index,
        };

        let cover_bytes = self.repo.book_cover_jpeg_bytes(&profile, id);
        let outcome = self
            .epub
            .polish(&epub_path, &pmeta, cover_bytes.as_deref())?;
        let updated = self
            .repo
            .update_book_file_size(&profile, id, outcome.file_size)?;

        Ok(PolishResult {
            file_size: outcome.file_size,
            replaced_cover: outcome.replaced_cover,
            removed_old_covers: outcome.removed_old_covers,
            book: updated,
        })
    }

    pub fn bulk_polish_books(&self, ids: Vec<String>) -> AppResult<BulkPolishResult> {
        let mut polished = 0usize;
        let mut failed = 0usize;
        let mut errors = Vec::new();
        for id in ids {
            match self.polish_book(&id) {
                Ok(_) => polished += 1,
                Err(e) => {
                    failed += 1;
                    errors.push(e.to_string());
                }
            }
        }
        Ok(BulkPolishResult {
            polished,
            failed,
            errors,
        })
    }

    pub fn recount_book_words(&self, id: &str) -> AppResult<Book> {
        let profile = self.profiles.active_profile()?;
        let epub_path = self.repo.book_epub_path(&profile, id)?;
        let words = self.epub.count_words(&epub_path)?;
        self.repo.update_book_word_count(&profile, id, words)
    }

    pub fn recount_all_words(&self) -> AppResult<usize> {
        let profile = self.profiles.active_profile()?;
        let ids = self.repo.list_book_ids(&profile)?;
        let mut count = 0usize;
        for id in ids {
            if let Ok(epub_path) = self.repo.book_epub_path(&profile, &id) {
                if let Ok(words) = self.epub.count_words(&epub_path) {
                    if self.repo.update_book_word_count(&profile, &id, words).is_ok() {
                        count += 1;
                    }
                }
            }
        }
        Ok(count)
    }

    pub fn export_catalog_csv(&self, dest_dir: &str) -> AppResult<String> {
        let profile = self.profiles.active_profile()?;
        self.repo.export_catalog_csv(&profile, Path::new(dest_dir))
    }

    pub fn backup_library(&self, dest_dir: &str) -> AppResult<BackupResult> {
        let profile = self.profiles.active_profile()?;
        self.repo.backup_library(&profile, Path::new(dest_dir))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::library::models::{CalibreBookRecord, LibrarySnapshot};
    use crate::features::metadata::models::OnlineMetadataCandidate;
    use crate::features::metadata::ports::MetadataGateway;
    use crate::features::profiles::ports::ProfileStore;
    use crate::shared::epub::models::{EpubMetadata, EpubPolishOutcome};
    use crate::shared::text::{compute_decade, compute_reading_minutes, norm_key};
    use std::sync::Mutex;

    struct InMemProfileStore;
    impl ProfileStore for InMemProfileStore {
        fn active_profile_name(&self) -> AppResult<String> {
            Ok("Test".into())
        }
        fn save_active_profile(&self, _name: &str) -> AppResult<()> {
            Ok(())
        }
        fn list_profile_names(&self) -> AppResult<Vec<String>> {
            Ok(vec!["Test".into()])
        }
        fn count_profile_books(&self, _name: &str) -> AppResult<usize> {
            Ok(0)
        }
        fn ensure_profile_dir(&self, _name: &str) -> AppResult<()> {
            Ok(())
        }
        fn profile_exists(&self, _name: &str) -> AppResult<bool> {
            Ok(true)
        }
    }

    struct InMemLibraryRepo {
        books: Mutex<Vec<Book>>,
        collections: Mutex<Vec<String>>,
    }

    impl InMemLibraryRepo {
        fn new() -> Self {
            Self {
                books: Mutex::new(Vec::new()),
                collections: Mutex::new(vec!["Empty".into()]),
            }
        }
    }

    impl LibraryRepository for InMemLibraryRepo {
        fn load_library(&self, _profile: &str) -> AppResult<LibrarySnapshot> {
            Ok(LibrarySnapshot {
                books: self.books.lock().unwrap().clone(),
                custom_collections: self.collections.lock().unwrap().clone(),
                last_backup_dir: None,
                last_backup_at: None,
            })
        }
        fn get_book(&self, _profile: &str, id: &str) -> AppResult<Book> {
            self.books
                .lock()
                .unwrap()
                .iter()
                .find(|b| b.id == id)
                .cloned()
                .ok_or_else(|| AppError::NotFound("missing".into()))
        }
        fn book_exists_by_title_author(
            &self,
            _profile: &str,
            title: &str,
            authors: &str,
        ) -> AppResult<bool> {
            Ok(self.books.lock().unwrap().iter().any(|b| {
                b.title.eq_ignore_ascii_case(title) && b.authors.eq_ignore_ascii_case(authors)
            }))
        }
        fn insert_book(
            &self,
            _profile: &str,
            rec: &NewBookRecord,
            _src: &Path,
        ) -> AppResult<Book> {
            let mut list = self.books.lock().unwrap();
            let id = format!("b{}", list.len() + 1);
            let book = Book {
                id,
                title: rec.title.clone(),
                authors: rec.authors.clone(),
                publisher: rec.publisher.clone(),
                language: rec.language.clone(),
                description: rec.description.clone(),
                pub_year: rec.pub_year,
                decade: compute_decade(rec.pub_year),
                tags: rec.tags.clone(),
                word_count: rec.word_count,
                reading_minutes: compute_reading_minutes(rec.word_count),
                custom_fields: BTreeMap::new(),
                series: rec.series.clone(),
                series_index: rec.series_index,
                collection: rec.collection.clone(),
                percent_read: rec.percent_read,
                file_size: 1000,
                has_cover: false,
                cover_data_url: None,
                added_at: "now".into(),
                updated_at: "now".into(),
            };
            list.push(book.clone());
            Ok(book)
        }
        fn update_book(&self, _profile: &str, u: &BookUpdate) -> AppResult<Book> {
            let mut list = self.books.lock().unwrap();
            let b = list
                .iter_mut()
                .find(|x| x.id == u.id)
                .ok_or_else(|| AppError::NotFound("missing".into()))?;
            b.title = u.title.trim().to_string();
            b.percent_read = u.percent_read.clamp(0, 100);
            b.collection = u.collection.trim().to_string();
            b.pub_year = u.pub_year;
            b.decade = compute_decade(u.pub_year);
            Ok(b.clone())
        }
        fn update_book_cover_from_file(
            &self,
            _p: &str,
            id: &str,
            _img: &Path,
        ) -> AppResult<Book> {
            self.get_book(_p, id)
        }
        fn update_book_file_size(&self, _p: &str, id: &str, sz: u64) -> AppResult<Book> {
            let mut list = self.books.lock().unwrap();
            let b = list
                .iter_mut()
                .find(|x| x.id == id)
                .ok_or_else(|| AppError::NotFound("missing".into()))?;
            b.file_size = sz;
            Ok(b.clone())
        }
        fn update_book_word_count(&self, _p: &str, id: &str, wc: u64) -> AppResult<Book> {
            let mut list = self.books.lock().unwrap();
            let b = list
                .iter_mut()
                .find(|x| x.id == id)
                .ok_or_else(|| AppError::NotFound("missing".into()))?;
            b.word_count = Some(wc);
            b.reading_minutes = compute_reading_minutes(Some(wc));
            Ok(b.clone())
        }
        fn update_book_progress(&self, _p: &str, id: &str, pct: i32) -> AppResult<()> {
            let mut list = self.books.lock().unwrap();
            if let Some(b) = list.iter_mut().find(|x| x.id == id) {
                b.percent_read = pct;
            }
            Ok(())
        }
        fn update_book_progress_if_higher(
            &self,
            _p: &str,
            title_norm: &str,
            pct: i32,
        ) -> AppResult<bool> {
            let mut list = self.books.lock().unwrap();
            let mut hit = false;
            for b in list.iter_mut() {
                if norm_key(&b.title) == title_norm && pct > b.percent_read {
                    b.percent_read = pct;
                    hit = true;
                }
            }
            Ok(hit)
        }
        fn delete_book(&self, _p: &str, id: &str) -> AppResult<()> {
            self.books.lock().unwrap().retain(|b| b.id != id);
            Ok(())
        }
        fn bulk_update_books(&self, _p: &str, req: &BulkBookUpdate) -> AppResult<usize> {
            let mut list = self.books.lock().unwrap();
            let mut count = 0;
            for b in list.iter_mut() {
                if req.ids.contains(&b.id) {
                    if let Some(ref c) = req.collection {
                        b.collection = c.clone();
                    }
                    if let Some(p) = req.percent_read {
                        b.percent_read = p.clamp(0, 100);
                    }
                    count += 1;
                }
            }
            Ok(count)
        }
        fn create_collection(&self, _p: &str, name: &str) -> AppResult<()> {
            self.collections.lock().unwrap().push(name.to_string());
            Ok(())
        }
        fn delete_collection(&self, _p: &str, name: &str) -> AppResult<()> {
            self.collections.lock().unwrap().retain(|c| c != name);
            Ok(())
        }
        fn list_book_ids(&self, _p: &str) -> AppResult<Vec<String>> {
            Ok(self.books.lock().unwrap().iter().map(|b| b.id.clone()).collect())
        }
        fn book_epub_path(&self, _p: &str, id: &str) -> AppResult<PathBuf> {
            Ok(PathBuf::from(format!("/virtual/{id}.epub")))
        }
        fn book_cover_jpeg_bytes(&self, _p: &str, _id: &str) -> Option<Vec<u8>> {
            None
        }
        fn library_dir(&self, _p: &str) -> AppResult<PathBuf> {
            Ok(PathBuf::from("/virtual/lib"))
        }
        fn export_catalog_csv(&self, _p: &str, dest: &Path) -> AppResult<String> {
            Ok(dest.join("out.csv").to_string_lossy().into_owned())
        }
        fn backup_library(&self, _p: &str, dest: &Path) -> AppResult<BackupResult> {
            Ok(BackupResult {
                dest_dir: dest.to_string_lossy().into_owned(),
                files_copied: 1,
                csv_path: dest.join("out.csv").to_string_lossy().into_owned(),
                timestamp: "now".into(),
            })
        }
    }

    struct StubEpubEngine;
    impl EpubEngine for StubEpubEngine {
        fn parse(&self, _path: &Path) -> AppResult<EpubMetadata> {
            Ok(EpubMetadata {
                title: "Dune".into(),
                authors: "Frank Herbert".into(),
                pub_year: Some(1965),
                word_count: Some(187_000),
                ..Default::default()
            })
        }
        fn count_words(&self, _path: &Path) -> AppResult<u64> {
            Ok(25_000)
        }
        fn check_health(&self, _path: &Path) -> EpubHealthReport {
            EpubHealthReport {
                ok: true,
                chapter_count: 10,
                issues: vec![],
                warnings: vec![],
            }
        }
        fn polish(
            &self,
            _epub_path: &Path,
            _meta: &PolishMetadata,
            _cover_jpeg: Option<&[u8]>,
        ) -> AppResult<EpubPolishOutcome> {
            Ok(EpubPolishOutcome {
                file_size: 4200,
                replaced_cover: false,
                removed_old_covers: 0,
            })
        }
        fn to_kepub(&self, _src: &Path, _dst: &Path) -> AppResult<()> {
            Ok(())
        }
    }

    struct StubCalibreSource;
    impl CalibreSource for StubCalibreSource {
        fn read_calibre_books(&self, _dir: &Path) -> AppResult<Vec<CalibreBookRecord>> {
            Ok(vec![])
        }
    }

    struct StubMetadataGateway;
    impl MetadataGateway for StubMetadataGateway {
        fn search(&self, _query: &str) -> AppResult<Vec<OnlineMetadataCandidate>> {
            Ok(vec![])
        }
        fn download_cover(&self, _url: &str) -> AppResult<PathBuf> {
            Err(AppError::Network("offline".into()))
        }
    }

    #[test]
    fn library_service_works_purely_with_mocked_ports() {
        let svc = LibraryService::new(
            Arc::new(InMemLibraryRepo::new()),
            Arc::new(ProfileService::new(Arc::new(InMemProfileStore))),
            Arc::new(StubEpubEngine),
            Arc::new(StubCalibreSource),
            Arc::new(MetadataService::new(Arc::new(StubMetadataGateway))),
        );

        let imp = svc.import_epubs(vec!["/fake/dune.epub".into(), "/fake/dune.epub".into()]).unwrap();
        assert_eq!(imp.imported, 1);
        assert_eq!(imp.skipped, 1);

        let lib = svc.get_library().unwrap();
        assert_eq!(lib.stats.total_books, 1);
        assert_eq!(lib.stats.unread_books, 1);
        assert_eq!(lib.books[0].decade.as_deref(), Some("1960s"));
        assert_eq!(lib.books[0].reading_minutes, Some(748));
        assert!(lib.stats.collections.contains(&"Empty".to_string()));

        assert!(svc.create_collection("   ").is_err());
        assert!(svc.create_collection(&"a".repeat(61)).is_err());
        let lib2 = svc.create_collection("Favorites").unwrap();
        assert!(lib2.stats.collections.contains(&"Favorites".to_string()));

        let recounted = svc.recount_book_words("b1").unwrap();
        assert_eq!(recounted.word_count, Some(25_000));
        assert_eq!(recounted.reading_minutes, Some(100));

        let empty_title = BookUpdate {
            id: "b1".into(),
            title: "  ".into(),
            authors: "Frank Herbert".into(),
            publisher: None,
            language: None,
            description: None,
            pub_year: None,
            tags: vec![],
            custom_fields: BTreeMap::new(),
            collection: "Favorites".into(),
            percent_read: 50,
            series: None,
            series_index: None,
        };
        assert!(svc.update_book(empty_title).is_err());

        assert_eq!(svc.bulk_delete_books(vec!["b1".into()]).unwrap(), 1);
        assert_eq!(svc.get_library().unwrap().stats.total_books, 0);
    }
}
