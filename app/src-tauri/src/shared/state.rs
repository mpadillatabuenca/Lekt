use std::sync::Arc;

use crate::features::devices::service::DeviceService;
use crate::features::highlights::service::HighlightsService;
use crate::features::library::service::LibraryService;
use crate::features::metadata::service::MetadataService;
use crate::features::profiles::service::ProfileService;
use crate::features::system::service::SystemService;
use crate::features::wifi_sync::service::WifiSyncService;

pub struct AppState {
    pub system: Arc<SystemService>,
    pub profiles: Arc<ProfileService>,
    pub metadata: Arc<MetadataService>,
    pub library: Arc<LibraryService>,
    pub highlights: Arc<HighlightsService>,
    pub devices: Arc<DeviceService>,
    pub wifi_sync: Arc<WifiSyncService>,
}
