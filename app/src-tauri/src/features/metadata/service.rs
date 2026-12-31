use std::path::PathBuf;
use std::sync::Arc;

use crate::features::metadata::models::OnlineMetadataCandidate;
use crate::features::metadata::ports::MetadataGateway;
use crate::shared::error::{AppError, AppResult};

pub struct MetadataService {
    gateway: Arc<dyn MetadataGateway>,
}

impl MetadataService {
    pub fn new(gateway: Arc<dyn MetadataGateway>) -> Self {
        Self { gateway }
    }

    pub fn search_online_metadata(&self, query: &str) -> AppResult<Vec<OnlineMetadataCandidate>> {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("Search query cannot be empty.".into()));
        }
        self.gateway.search(trimmed)
    }

    pub fn download_cover_to_temp(&self, cover_url: &str) -> AppResult<PathBuf> {
        let trimmed = cover_url.trim();
        if !trimmed.starts_with("https://") && !trimmed.starts_with("http://") {
            return Err(AppError::Validation("Invalid cover URL.".into()));
        }
        self.gateway.download_cover(trimmed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockGateway;
    impl MetadataGateway for MockGateway {
        fn search(&self, query: &str) -> AppResult<Vec<OnlineMetadataCandidate>> {
            Ok(vec![OnlineMetadataCandidate {
                title: query.to_string(),
                authors: "Test Author".into(),
                publisher: None,
                first_publish_year: Some(2020),
                cover_url: Some("https://example.com/c.jpg".into()),
            }])
        }
        fn download_cover(&self, url: &str) -> AppResult<PathBuf> {
            Ok(PathBuf::from(url))
        }
    }

    #[test]
    fn validates_query_and_cover_url() {
        let svc = MetadataService::new(Arc::new(MockGateway));
        assert!(svc.search_online_metadata("  ").is_err());
        assert_eq!(svc.search_online_metadata(" Dune ").unwrap()[0].title, "Dune");
        assert!(svc.download_cover_to_temp("file:///etc/passwd").is_err());
        assert!(svc.download_cover_to_temp("https://example.com/c.jpg").is_ok());
    }
}
