use std::fs;
use std::path::{Path, PathBuf};

use crate::shared::error::{AppError, AppResult};

pub const DEFAULT_PROFILE: &str = "Default";

#[derive(Debug, Clone)]
pub struct StorageLayout {
    root: PathBuf,
}

impl StorageLayout {
    pub fn default_root() -> AppResult<Self> {
        let base = dirs::data_local_dir()
            .or_else(dirs::home_dir)
            .ok_or_else(|| AppError::Io("Could not determine local app data directory".into()))?;
        Self::with_root(base.join("Lekt"))
    }

    pub fn with_root(root: PathBuf) -> AppResult<Self> {
        fs::create_dir_all(&root)
            .map_err(|e| AppError::Io(format!("Could not create {root:?}: {e}")))?;
        Ok(Self { root })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn app_state_path(&self) -> PathBuf {
        self.root.join("app_state.json")
    }

    pub fn saved_devices_path(&self) -> PathBuf {
        self.root.join("saved_devices.json")
    }

    pub fn kosync_progress_path(&self) -> PathBuf {
        self.root.join("kosync_progress.json")
    }

    pub fn kobo_db_backups_dir(&self) -> AppResult<PathBuf> {
        let dir = self.root.join("kobo_db_backups");
        fs::create_dir_all(&dir)
            .map_err(|e| AppError::Io(format!("Could not create kobo_db_backups/: {e}")))?;
        Ok(dir)
    }

    pub fn libraries_root(&self) -> AppResult<PathBuf> {
        let libs = self.root.join("libraries");
        let legacy = self.root.join("library");
        let default_dir = libs.join(DEFAULT_PROFILE);

        if legacy.exists() && !default_dir.exists() {
            fs::create_dir_all(&libs)
                .map_err(|e| AppError::Io(format!("Could not create libraries/: {e}")))?;
            let _ = fs::rename(&legacy, &default_dir);
        }

        fs::create_dir_all(&libs)
            .map_err(|e| AppError::Io(format!("Could not create libraries/: {e}")))?;
        Ok(libs)
    }

    pub fn profile_dir(&self, profile: &str) -> AppResult<PathBuf> {
        let dir = self.libraries_root()?.join(profile);
        fs::create_dir_all(dir.join("books"))
            .map_err(|e| AppError::Io(format!("Could not create books/: {e}")))?;
        fs::create_dir_all(dir.join("covers"))
            .map_err(|e| AppError::Io(format!("Could not create covers/: {e}")))?;
        Ok(dir)
    }

    pub fn library_db_path(&self, profile: &str) -> AppResult<PathBuf> {
        Ok(self.profile_dir(profile)?.join("library.db"))
    }

    pub fn book_epub_path(&self, profile: &str, book_id: &str) -> AppResult<PathBuf> {
        Ok(self
            .profile_dir(profile)?
            .join("books")
            .join(book_id)
            .join("book.epub"))
    }

    pub fn book_cover_path(&self, profile: &str, book_id: &str, ext: &str) -> AppResult<PathBuf> {
        Ok(self
            .profile_dir(profile)?
            .join("covers")
            .join(format!("{book_id}.{ext}")))
    }
}
