use crate::shared::error::AppResult;

pub trait ProfileStore: Send + Sync {
    fn active_profile_name(&self) -> AppResult<String>;
    fn save_active_profile(&self, name: &str) -> AppResult<()>;
    fn list_profile_names(&self) -> AppResult<Vec<String>>;
    fn count_profile_books(&self, name: &str) -> AppResult<usize>;
    fn ensure_profile_dir(&self, name: &str) -> AppResult<()>;
    fn profile_exists(&self, name: &str) -> AppResult<bool>;
}
