use std::path::Path;

use crate::features::highlights::models::{ExportResult, HighlightItem};
use crate::shared::error::AppResult;

pub trait KoboHighlightReader: Send + Sync {
    fn read_kobo_highlights(&self, mount_path: &Path) -> AppResult<Vec<HighlightItem>>;
}

pub trait KindleClippingsReader: Send + Sync {
    fn read_kindle_clippings(&self, clippings_path: &Path) -> AppResult<Vec<HighlightItem>>;
}

pub trait HighlightExporter: Send + Sync {
    fn export_markdown(&self, items: &[HighlightItem], output_dir: &Path)
        -> AppResult<ExportResult>;
}
