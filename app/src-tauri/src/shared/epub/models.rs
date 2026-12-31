use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default)]
pub struct EpubMetadata {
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
    pub cover_bytes: Option<Vec<u8>>,
    pub cover_ext: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct PolishMetadata {
    pub title: String,
    pub authors: String,
    pub publisher: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub pub_year: Option<i32>,
    pub tags: Vec<String>,
    pub series: Option<String>,
    pub series_index: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EpubHealthReport {
    pub ok: bool,
    pub chapter_count: usize,
    pub issues: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct EpubPolishOutcome {
    pub file_size: u64,
    pub replaced_cover: bool,
    pub removed_old_covers: usize,
}
