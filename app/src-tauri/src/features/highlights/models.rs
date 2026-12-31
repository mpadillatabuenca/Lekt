use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighlightItem {
    pub bookmark_id: String,
    pub book_title: String,
    pub author: String,
    pub text: String,
    pub annotation: Option<String>,
    pub chapter_progress: f64,
    pub date_created: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub files_written: usize,
    pub output_dir: String,
}
