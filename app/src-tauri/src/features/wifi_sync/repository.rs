use std::collections::HashMap;
use std::fs;

use crate::features::wifi_sync::models::WifiProgressRecord;
use crate::features::wifi_sync::ports::KosyncProgressStore;
use crate::shared::error::{AppError, AppResult};
use crate::shared::paths::StorageLayout;

pub struct JsonKosyncProgressStore {
    layout: StorageLayout,
}

impl JsonKosyncProgressStore {
    pub fn new(layout: StorageLayout) -> Self {
        Self { layout }
    }
}

impl KosyncProgressStore for JsonKosyncProgressStore {
    fn load(&self) -> HashMap<String, WifiProgressRecord> {
        let path = self.layout.kosync_progress_path();
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<HashMap<String, WifiProgressRecord>>(&s).ok())
            .unwrap_or_default()
    }

    fn save(&self, map: &HashMap<String, WifiProgressRecord>) -> AppResult<()> {
        let path = self.layout.kosync_progress_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let json = serde_json::to_string_pretty(map)?;
        fs::write(path, json)
            .map_err(|e| AppError::Io(format!("Failed to save KOSync progress: {e}")))?;
        Ok(())
    }
}
