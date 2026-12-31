pub mod features;
pub mod shared;

use std::sync::Arc;

use tauri::Manager;

use crate::features::devices::kobo_adapter::KoboSqliteAdapter;
use crate::features::devices::repository::JsonSavedDeviceStore;
use crate::features::devices::service::DeviceService;
use crate::features::devices::usb_adapter::{OsDeviceEjector, OsVolumeScanner};
use crate::features::highlights::kindle_parser::FsKindleClippingsReader;
use crate::features::highlights::kobo_reader::SqliteKoboHighlightReader;
use crate::features::highlights::markdown_exporter::FsMarkdownHighlightExporter;
use crate::features::highlights::service::HighlightsService;
use crate::features::library::calibre_adapter::ReadOnlyCalibreSource;
use crate::features::library::repository::SqliteLibraryRepository;
use crate::features::library::service::LibraryService;
use crate::features::metadata::openlibrary_adapter::CurlOpenLibraryAdapter;
use crate::features::metadata::service::MetadataService;
use crate::features::profiles::repository::FsProfileStore;
use crate::features::profiles::service::ProfileService;
use crate::features::system::os_adapter::OsSystemDialogAdapter;
use crate::features::system::service::SystemService;
use crate::features::wifi_sync::repository::JsonKosyncProgressStore;
use crate::features::wifi_sync::service::WifiSyncService;
use crate::shared::epub::ZipEpubEngine;
use crate::shared::paths::StorageLayout;
use crate::shared::state::AppState;

pub fn build_app_state(layout: StorageLayout) -> AppState {
    let epub = Arc::new(ZipEpubEngine::new());

    let system = Arc::new(SystemService::new(Arc::new(OsSystemDialogAdapter::new())));

    let profiles = Arc::new(ProfileService::new(Arc::new(FsProfileStore::new(
        layout.clone(),
    ))));

    let metadata = Arc::new(MetadataService::new(Arc::new(CurlOpenLibraryAdapter::new())));

    let library = Arc::new(LibraryService::new(
        Arc::new(SqliteLibraryRepository::new(layout.clone())),
        Arc::clone(&profiles),
        epub.clone(),
        Arc::new(ReadOnlyCalibreSource::new()),
        Arc::clone(&metadata),
    ));

    let highlights = Arc::new(HighlightsService::new(
        Arc::new(SqliteKoboHighlightReader::new()),
        Arc::new(FsKindleClippingsReader::new()),
        Arc::new(FsMarkdownHighlightExporter::new()),
    ));

    let devices = Arc::new(DeviceService::new(
        Arc::clone(&library),
        Arc::clone(&highlights),
        Arc::new(JsonSavedDeviceStore::new(layout.clone())),
        Arc::new(OsVolumeScanner::new()),
        Arc::new(OsDeviceEjector::new()),
        Arc::new(KoboSqliteAdapter::new(layout.clone(), epub.clone())),
    ));

    let wifi_sync = Arc::new(WifiSyncService::new(
        Arc::clone(&library),
        epub,
        Arc::new(JsonKosyncProgressStore::new(layout)),
    ));

    AppState {
        system,
        profiles,
        metadata,
        library,
        highlights,
        devices,
        wifi_sync,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let layout = StorageLayout::default_root()
                .map_err(|e| format!("Failed to initialize storage layout: {e}"))?;
            app.manage(build_app_state(layout));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            features::system::commands::pick_files,
            features::system::commands::pick_folder,
            features::system::commands::open_folder,
            features::profiles::commands::list_profiles,
            features::profiles::commands::create_profile,
            features::profiles::commands::switch_profile,
            features::library::commands::get_library,
            features::library::commands::import_epubs,
            features::library::commands::import_from_calibre,
            features::library::commands::update_book,
            features::library::commands::update_book_cover,
            features::library::commands::delete_book,
            features::library::commands::export_catalog_csv,
            features::library::commands::backup_library,
            features::library::commands::create_collection,
            features::library::commands::delete_collection,
            features::library::commands::bulk_update_books,
            features::library::commands::bulk_delete_books,
            features::library::commands::check_book_epub_health,
            features::library::commands::apply_online_cover,
            features::library::commands::polish_book,
            features::library::commands::bulk_polish_books,
            features::library::commands::recount_book_words,
            features::library::commands::recount_all_words,
            features::metadata::commands::search_online_metadata,
            features::devices::commands::detect_kobo,
            features::devices::commands::list_kobo_db_backups,
            features::devices::commands::get_kobo_db_backups_dir,
            features::devices::commands::check_kobo_health,
            features::devices::commands::backup_kobo_db,
            features::devices::commands::repair_kobo_db,
            features::devices::commands::send_book_to_kobo,
            features::devices::commands::sync_kobo,
            features::devices::commands::restore_progress_to_kobo,
            features::devices::commands::detect_devices,
            features::devices::commands::add_saved_device,
            features::devices::commands::remove_saved_device,
            features::devices::commands::sync_device,
            features::devices::commands::send_book_to_device,
            features::devices::commands::eject_device,
            features::devices::commands::scan_device_only_books,
            features::devices::commands::import_books_from_device,
            features::highlights::commands::get_kobo_highlights,
            features::highlights::commands::parse_kindle_clippings,
            features::highlights::commands::export_highlights_list_markdown,
            features::highlights::commands::export_highlights_markdown,
            features::highlights::commands::get_device_highlights,
            features::wifi_sync::commands::start_wifi_server,
            features::wifi_sync::commands::stop_wifi_server,
            features::wifi_sync::commands::get_wifi_server_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lekt");
}
