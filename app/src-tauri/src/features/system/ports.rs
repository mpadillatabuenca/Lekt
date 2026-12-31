use crate::shared::error::AppResult;

pub trait SystemDialogPort: Send + Sync {
    fn pick_files(
        &self,
        title: String,
        filter_name: String,
        extensions: Vec<String>,
        multiple: bool,
    ) -> AppResult<Vec<String>>;

    fn pick_folder(&self, title: String, default_dir: Option<String>) -> AppResult<Option<String>>;

    fn open_folder(&self, path: String) -> AppResult<()>;
}
