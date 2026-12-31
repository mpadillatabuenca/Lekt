use std::path::{Path, PathBuf};

use crate::features::library::models::{
    BackupResult, Book, BookUpdate, BulkBookUpdate, CalibreBookRecord, LibrarySnapshot,
    NewBookRecord,
};
use crate::shared::error::AppResult;

pub trait LibraryRepository: Send + Sync {
    fn load_library(&self, profile: &str) -> AppResult<LibrarySnapshot>;
    fn get_book(&self, profile: &str, id: &str) -> AppResult<Book>;
    fn book_exists_by_title_author(
        &self,
        profile: &str,
        title: &str,
        authors: &str,
    ) -> AppResult<bool>;
    fn insert_book(
        &self,
        profile: &str,
        record: &NewBookRecord,
        src_epub: &Path,
    ) -> AppResult<Book>;
    fn update_book(&self, profile: &str, update: &BookUpdate) -> AppResult<Book>;
    fn update_book_cover_from_file(
        &self,
        profile: &str,
        id: &str,
        image_path: &Path,
    ) -> AppResult<Book>;
    fn update_book_file_size(&self, profile: &str, id: &str, file_size: u64) -> AppResult<Book>;
    fn update_book_word_count(&self, profile: &str, id: &str, word_count: u64) -> AppResult<Book>;
    fn update_book_progress(&self, profile: &str, id: &str, pct: i32) -> AppResult<()>;
    fn update_book_progress_if_higher(
        &self,
        profile: &str,
        title_norm: &str,
        pct: i32,
    ) -> AppResult<bool>;
    fn delete_book(&self, profile: &str, id: &str) -> AppResult<()>;
    fn bulk_update_books(&self, profile: &str, req: &BulkBookUpdate) -> AppResult<usize>;
    fn create_collection(&self, profile: &str, name: &str) -> AppResult<()>;
    fn delete_collection(&self, profile: &str, name: &str) -> AppResult<()>;
    fn list_book_ids(&self, profile: &str) -> AppResult<Vec<String>>;
    fn book_epub_path(&self, profile: &str, id: &str) -> AppResult<PathBuf>;
    fn book_cover_jpeg_bytes(&self, profile: &str, id: &str) -> Option<Vec<u8>>;
    fn library_dir(&self, profile: &str) -> AppResult<PathBuf>;
    fn export_catalog_csv(&self, profile: &str, dest_dir: &Path) -> AppResult<String>;
    fn backup_library(&self, profile: &str, dest_dir: &Path) -> AppResult<BackupResult>;
}

pub trait CalibreSource: Send + Sync {
    fn read_calibre_books(&self, calibre_dir: &Path) -> AppResult<Vec<CalibreBookRecord>>;
}
