use std::path::Path;

use crate::shared::epub::models::{
    EpubHealthReport, EpubMetadata, EpubPolishOutcome, PolishMetadata,
};
use crate::shared::error::AppResult;

pub trait EpubEngine: Send + Sync {
    fn parse(&self, path: &Path) -> AppResult<EpubMetadata>;
    fn count_words(&self, path: &Path) -> AppResult<u64>;
    fn check_health(&self, path: &Path) -> EpubHealthReport;
    fn polish(
        &self,
        epub_path: &Path,
        meta: &PolishMetadata,
        cover_jpeg: Option<&[u8]>,
    ) -> AppResult<EpubPolishOutcome>;
    fn to_kepub(&self, src: &Path, dst: &Path) -> AppResult<()>;
}
