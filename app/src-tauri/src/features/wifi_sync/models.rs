use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiProgressRecord {
    pub document: String,
    pub book_title: Option<String>,
    pub progress: String,
    pub percentage: f64,
    pub device: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiServerStatus {
    pub running: bool,
    pub port: u16,
    pub lan_ip: String,
    pub web_url: String,
    pub opds_url: String,
    pub kosync_url: String,
    pub synced_items: Vec<WifiProgressRecord>,
}
