use std::fs;

use crate::features::devices::models::SavedDevice;
use crate::features::devices::ports::SavedDeviceStore;
use crate::shared::error::{AppError, AppResult};
use crate::shared::paths::StorageLayout;

pub struct JsonSavedDeviceStore {
    layout: StorageLayout,
}

impl JsonSavedDeviceStore {
    pub fn new(layout: StorageLayout) -> Self {
        Self { layout }
    }
}

impl SavedDeviceStore for JsonSavedDeviceStore {
    fn load(&self) -> Vec<SavedDevice> {
        let path = self.layout.saved_devices_path();
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<SavedDevice>>(&s).ok())
            .unwrap_or_default()
    }

    fn save(&self, items: &[SavedDevice]) -> AppResult<()> {
        let path = self.layout.saved_devices_path();
        let json = serde_json::to_string_pretty(items)?;
        fs::write(path, json)
            .map_err(|e| AppError::Io(format!("Failed to save devices: {e}")))?;
        Ok(())
    }
}
