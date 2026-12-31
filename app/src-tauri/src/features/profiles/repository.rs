use std::collections::BTreeSet;
use std::fs;

use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::features::profiles::ports::ProfileStore;
use crate::shared::error::{AppError, AppResult};
use crate::shared::paths::{StorageLayout, DEFAULT_PROFILE};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedAppState {
    active_profile: String,
}

pub struct FsProfileStore {
    layout: StorageLayout,
}

impl FsProfileStore {
    pub fn new(layout: StorageLayout) -> Self {
        Self { layout }
    }
}

impl ProfileStore for FsProfileStore {
    fn active_profile_name(&self) -> AppResult<String> {
        let p = self.layout.app_state_path();
        if let Ok(raw) = fs::read_to_string(&p) {
            if let Ok(st) = serde_json::from_str::<PersistedAppState>(&raw) {
                if !st.active_profile.trim().is_empty() {
                    return Ok(st.active_profile);
                }
            }
        }
        Ok(DEFAULT_PROFILE.to_string())
    }

    fn save_active_profile(&self, name: &str) -> AppResult<()> {
        let p = self.layout.app_state_path();
        let st = PersistedAppState {
            active_profile: name.to_string(),
        };
        let json = serde_json::to_string_pretty(&st)?;
        fs::write(&p, json)
            .map_err(|e| AppError::Io(format!("Failed to save active profile: {e}")))?;
        Ok(())
    }

    fn list_profile_names(&self) -> AppResult<Vec<String>> {
        let libs = self.layout.libraries_root()?;
        let active = self.active_profile_name()?;
        let mut names: BTreeSet<String> = BTreeSet::new();
        names.insert(active);
        if let Ok(entries) = fs::read_dir(&libs) {
            for e in entries.filter_map(|x| x.ok()) {
                if e.path().is_dir() {
                    names.insert(e.file_name().to_string_lossy().into_owned());
                }
            }
        }
        Ok(names.into_iter().collect())
    }

    fn count_profile_books(&self, name: &str) -> AppResult<usize> {
        let dir = self.layout.profile_dir(name)?;
        let db_path = dir.join("library.db");
        if !db_path.exists() {
            return Ok(0);
        }
        let count = Connection::open_with_flags(&db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .ok()
            .and_then(|c| {
                c.query_row("SELECT count(*) FROM books", [], |r| r.get::<_, usize>(0))
                    .ok()
            })
            .unwrap_or(0);
        Ok(count)
    }

    fn ensure_profile_dir(&self, name: &str) -> AppResult<()> {
        let _ = self.layout.profile_dir(name)?;
        Ok(())
    }

    fn profile_exists(&self, name: &str) -> AppResult<bool> {
        Ok(self.layout.libraries_root()?.join(name).is_dir())
    }
}
