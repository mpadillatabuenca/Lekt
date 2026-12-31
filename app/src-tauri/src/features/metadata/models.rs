use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlineMetadataCandidate {
    pub title: String,
    pub authors: String,
    pub publisher: Option<String>,
    pub first_publish_year: Option<i32>,
    pub cover_url: Option<String>,
}
