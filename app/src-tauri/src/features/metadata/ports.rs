use std::path::PathBuf;

use crate::features::metadata::models::OnlineMetadataCandidate;
use crate::shared::error::AppResult;

pub trait MetadataGateway: Send + Sync {
    fn search(&self, query: &str) -> AppResult<Vec<OnlineMetadataCandidate>>;
    fn download_cover(&self, cover_url: &str) -> AppResult<PathBuf>;
}
