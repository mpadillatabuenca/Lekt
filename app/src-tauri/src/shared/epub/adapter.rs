use std::path::Path;

use crate::shared::epub::kepub::epub_to_kepub;
use crate::shared::epub::models::{
    EpubHealthReport, EpubMetadata, EpubPolishOutcome, PolishMetadata,
};
use crate::shared::epub::polisher::polish_epub;
use crate::shared::epub::ports::EpubEngine;
use crate::shared::epub::reader::{check_epub_health, count_epub_words, parse_epub};
use crate::shared::error::AppResult;

#[derive(Debug, Default, Clone)]
pub struct ZipEpubEngine;

impl ZipEpubEngine {
    pub fn new() -> Self {
        Self
    }
}

impl EpubEngine for ZipEpubEngine {
    fn parse(&self, path: &Path) -> AppResult<EpubMetadata> {
        parse_epub(path)
    }

    fn count_words(&self, path: &Path) -> AppResult<u64> {
        count_epub_words(path)
    }

    fn check_health(&self, path: &Path) -> EpubHealthReport {
        check_epub_health(path)
    }

    fn polish(
        &self,
        epub_path: &Path,
        meta: &PolishMetadata,
        cover_jpeg: Option<&[u8]>,
    ) -> AppResult<EpubPolishOutcome> {
        polish_epub(epub_path, meta, cover_jpeg)
    }

    fn to_kepub(&self, src: &Path, dst: &Path) -> AppResult<()> {
        epub_to_kepub(src, dst)
    }
}
