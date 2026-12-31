use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceKind {
    Kobo,
    Kindle,
    Pocketbook,
    Koreader,
    Android,
    Folder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedDevice {
    pub id: String,
    pub name: String,
    pub kind: DeviceKind,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KoboHealthReport {
    pub integrity_ok: bool,
    pub integrity_messages: Vec<String>,
    pub page_size: i64,
    pub sideloaded_books: i64,
    pub active_shelves: i64,
    pub highlight_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KoboDeviceInfo {
    pub mount_path: String,
    pub model_name: String,
    pub model_id: String,
    pub screen_width: u32,
    pub screen_height: u32,
    pub serial: String,
    pub firmware: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub health: KoboHealthReport,
    pub last_db_backup: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbBackupItem {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    pub backup_path: String,
    pub sent_books: usize,
    pub updated_collections: usize,
    pub pulled_progress: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub backup_path: String,
    pub restored_books: usize,
    pub skipped_books: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairResult {
    pub backup_path: String,
    pub integrity_ok: bool,
    pub page_size: i64,
    pub preserved_user: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceOnlyBook {
    pub title: String,
    pub path: String,
    pub file_size: u64,
    pub format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub kind: DeviceKind,
    pub mount_path: String,
    pub connected: bool,
    pub saved: bool,
    pub format: String,
    pub firmware: String,
    pub serial: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub book_count: usize,
    pub highlight_count: usize,
    pub has_koreader: bool,
    pub kobo_health: Option<KoboHealthReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSyncResult {
    pub device_name: String,
    pub sent_books: usize,
    pub updated_collections: usize,
    pub pulled_progress: usize,
    pub backup_path: Option<String>,
    pub warnings: Vec<String>,
}
