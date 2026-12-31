use std::sync::Arc;

use crate::features::system::ports::SystemDialogPort;
use crate::shared::error::AppResult;

pub struct SystemService {
    dialogs: Arc<dyn SystemDialogPort>,
}

impl SystemService {
    pub fn new(dialogs: Arc<dyn SystemDialogPort>) -> Self {
        Self { dialogs }
    }

    pub fn pick_files(
        &self,
        title: String,
        filter_name: String,
        extensions: Vec<String>,
        multiple: bool,
    ) -> AppResult<Vec<String>> {
        self.dialogs
            .pick_files(title, filter_name, extensions, multiple)
    }

    pub fn pick_folder(&self, title: String, default_dir: Option<String>) -> AppResult<Option<String>> {
        self.dialogs.pick_folder(title, default_dir)
    }

    pub fn open_folder(&self, path: String) -> AppResult<()> {
        self.dialogs.open_folder(path)
    }
}
