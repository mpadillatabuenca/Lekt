use std::collections::HashMap;

use crate::features::wifi_sync::models::WifiProgressRecord;
use crate::shared::error::AppResult;

pub trait KosyncProgressStore: Send + Sync {
    fn load(&self) -> HashMap<String, WifiProgressRecord>;
    fn save(&self, map: &HashMap<String, WifiProgressRecord>) -> AppResult<()>;
}
