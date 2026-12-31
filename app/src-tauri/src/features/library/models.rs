use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Book {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub publisher: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub pub_year: Option<i32>,
    pub decade: Option<String>,
    pub tags: Vec<String>,
    pub word_count: Option<u64>,
    pub reading_minutes: Option<u32>,
    pub custom_fields: BTreeMap<String, String>,
    pub series: Option<String>,
    pub series_index: Option<f64>,
    pub collection: String,
    pub percent_read: i32,
    pub file_size: u64,
    pub has_cover: bool,
    pub cover_data_url: Option<String>,
    pub added_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookUpdate {
    pub id: String,
    pub title: String,
    pub authors: String,
    pub publisher: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub pub_year: Option<i32>,
    pub tags: Vec<String>,
    pub custom_fields: BTreeMap<String, String>,
    pub collection: String,
    pub percent_read: i32,
    pub series: Option<String>,
    pub series_index: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PolishResult {
    pub file_size: u64,
    pub replaced_cover: bool,
    pub removed_old_covers: usize,
    pub book: Book,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkPolishResult {
    pub polished: usize,
    pub failed: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BulkBookUpdate {
    pub ids: Vec<String>,
    pub collection: Option<String>,
    pub percent_read: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OriginCount {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryStats {
    pub total_books: usize,
    pub finished_books: usize,
    pub reading_books: usize,
    pub unread_books: usize,
    pub collections: Vec<String>,
    pub origin_counts: Vec<OriginCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryResponse {
    pub books: Vec<Book>,
    pub stats: LibraryStats,
    pub library_dir: String,
    pub active_profile: String,
    pub profiles: Vec<String>,
    pub last_backup_dir: Option<String>,
    pub last_backup_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub imported: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub dest_dir: String,
    pub files_copied: usize,
    pub csv_path: String,
    pub timestamp: String,
}

#[derive(Debug, Clone)]
pub struct CalibreBookRecord {
    pub title: String,
    pub authors: Option<String>,
    pub series: Option<String>,
    pub series_index: Option<f64>,
    pub collection: Option<String>,
    pub percent_read: Option<i32>,
    pub epub_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct NewBookRecord {
    pub title: String,
    pub authors: String,
    pub publisher: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub pub_year: Option<i32>,
    pub tags: Vec<String>,
    pub word_count: Option<u64>,
    pub series: Option<String>,
    pub series_index: Option<f64>,
    pub collection: String,
    pub percent_read: i32,
    pub cover_bytes: Option<Vec<u8>>,
    pub cover_ext: Option<String>,
}

#[derive(Debug, Clone)]
pub struct LibrarySnapshot {
    pub books: Vec<Book>,
    pub custom_collections: Vec<String>,
    pub last_backup_dir: Option<String>,
    pub last_backup_at: Option<String>,
}
