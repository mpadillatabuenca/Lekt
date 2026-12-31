use std::path::{Path, PathBuf};

use crate::features::devices::models::{
    DbBackupItem, KoboDeviceInfo, KoboHealthReport, RepairResult, RestoreResult, SavedDevice,
    SyncResult,
};
use crate::features::library::models::Book;
use crate::shared::error::AppResult;

pub trait SavedDeviceStore: Send + Sync {
    fn load(&self) -> Vec<SavedDevice>;
    fn save(&self, items: &[SavedDevice]) -> AppResult<()>;
}

pub trait VolumeScanner: Send + Sync {
    fn list_candidate_mounts(&self) -> Vec<PathBuf>;
    fn volume_space(&self, mount: &Path) -> (u64, u64);
}

pub trait DeviceEjector: Send + Sync {
    fn eject(&self, mount_path: &Path) -> AppResult<()>;
}

pub trait KoboDeviceGateway: Send + Sync {
    fn backups_dir(&self) -> AppResult<PathBuf>;
    fn list_backups(&self) -> AppResult<Vec<DbBackupItem>>;
    fn detect_at(&self, mount: &Path, space: (u64, u64)) -> AppResult<KoboDeviceInfo>;
    fn check_health(&self, mount: &Path) -> AppResult<KoboHealthReport>;
    fn backup_db(&self, mount: &Path) -> AppResult<String>;
    fn repair_db(&self, mount: &Path) -> AppResult<RepairResult>;
    fn send_book(&self, mount: &Path, book: &Book, src_epub: &Path) -> AppResult<String>;
    fn sync_library(
        &self,
        mount: &Path,
        books: &[(Book, PathBuf)],
    ) -> AppResult<(SyncResult, Vec<(String, i32)>)>;
    fn restore_progress(&self, mount: &Path, local_progress: &[(String, i32)]) -> AppResult<RestoreResult>;
}
