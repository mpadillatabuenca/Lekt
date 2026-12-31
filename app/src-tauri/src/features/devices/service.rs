use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use uuid::Uuid;
use walkdir::WalkDir;

use crate::features::devices::koreader::{
    inspect_pocketbook_db, read_kindle_version, scan_koreader_sdr_progress,
};
use crate::features::devices::models::{
    DbBackupItem, DeviceInfo, DeviceKind, DeviceOnlyBook, DeviceSyncResult, KoboDeviceInfo,
    KoboHealthReport, RepairResult, RestoreResult, SavedDevice, SyncResult,
};
use crate::features::devices::ports::{
    DeviceEjector, KoboDeviceGateway, SavedDeviceStore, VolumeScanner,
};
use crate::features::highlights::service::HighlightsService;
use crate::features::library::models::{Book, ImportResult};
use crate::features::library::service::LibraryService;
use crate::shared::error::{AppError, AppResult};
use crate::shared::text::{norm_key, sanitize_filename};

fn count_ebooks(dir: &Path, exts: &[&str], max_depth: usize) -> usize {
    if !dir.exists() {
        return 0;
    }
    WalkDir::new(dir)
        .max_depth(max_depth)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .filter(|e| {
            e.path()
                .extension()
                .and_then(|s| s.to_str())
                .map(|ext| exts.iter().any(|x| ext.eq_ignore_ascii_case(x)))
                .unwrap_or(false)
        })
        .count()
}

fn target_root_for(kind: DeviceKind, mount: &Path) -> PathBuf {
    match kind {
        DeviceKind::Kindle => mount.join("documents").join("Lekt"),
        DeviceKind::Pocketbook | DeviceKind::Koreader | DeviceKind::Android => {
            mount.join("Books").join("Lekt")
        }
        DeviceKind::Folder | DeviceKind::Kobo => mount.join("Lekt"),
    }
}

pub struct DeviceService {
    library: Arc<LibraryService>,
    highlights: Arc<HighlightsService>,
    saved_store: Arc<dyn SavedDeviceStore>,
    scanner: Arc<dyn VolumeScanner>,
    ejector: Arc<dyn DeviceEjector>,
    kobo: Arc<dyn KoboDeviceGateway>,
}

impl DeviceService {
    pub fn new(
        library: Arc<LibraryService>,
        highlights: Arc<HighlightsService>,
        saved_store: Arc<dyn SavedDeviceStore>,
        scanner: Arc<dyn VolumeScanner>,
        ejector: Arc<dyn DeviceEjector>,
        kobo: Arc<dyn KoboDeviceGateway>,
    ) -> Self {
        Self {
            library,
            highlights,
            saved_store,
            scanner,
            ejector,
            kobo,
        }
    }

    fn classify_mount(&self, root: &Path) -> Option<DeviceInfo> {
        let mount_str = root.to_string_lossy().into_owned();
        let drive_id = format!("usb:{}", mount_str.trim_end_matches(&['\\', '/'][..]));

        if root.join(".kobo").join("KoboReader.sqlite").exists() {
            let space = self.scanner.volume_space(root);
            if let Ok(k) = self.kobo.detect_at(root, space) {
                return Some(DeviceInfo {
                    id: drive_id,
                    name: k.model_name,
                    kind: DeviceKind::Kobo,
                    mount_path: k.mount_path,
                    connected: true,
                    saved: false,
                    format: "KEPUB".to_string(),
                    firmware: k.firmware,
                    serial: k.serial,
                    free_bytes: k.free_bytes,
                    total_bytes: k.total_bytes,
                    book_count: k.health.sideloaded_books.max(0) as usize,
                    highlight_count: k.health.highlight_count.max(0) as usize,
                    has_koreader: root.join(".adds").join("koreader").exists(),
                    kobo_health: Some(k.health),
                });
            }
        }

        let docs = root.join("documents");
        if docs.exists()
            && (root.join("system").join("version.txt").exists()
                || docs.join("My Clippings.txt").exists()
                || root.join(".active_content_sandbox").exists())
        {
            let (name, firmware) = read_kindle_version(root);
            let (free_bytes, total_bytes) = self.scanner.volume_space(root);
            let book_count = count_ebooks(&docs, &["azw3", "mobi", "kfx", "epub", "pdf"], 4);
            let clippings_path = docs.join("My Clippings.txt");
            let highlight_count = if clippings_path.exists() {
                self.highlights
                    .parse_kindle_clippings(&clippings_path.to_string_lossy())
                    .map(|v| v.len())
                    .unwrap_or(0)
            } else {
                0
            };
            return Some(DeviceInfo {
                id: drive_id,
                name,
                kind: DeviceKind::Kindle,
                mount_path: mount_str,
                connected: true,
                saved: false,
                format: "EPUB".to_string(),
                firmware,
                serial: String::new(),
                free_bytes,
                total_bytes,
                book_count,
                highlight_count,
                has_koreader: root.join("koreader").exists(),
                kobo_health: None,
            });
        }

        if root.join("system").join("config").exists()
            || root
                .join("system")
                .join("explorer-3")
                .join("explorer-3.db")
                .exists()
        {
            let (free_bytes, total_bytes) = self.scanner.volume_space(root);
            let db_count = inspect_pocketbook_db(root).map(|(c, _)| c);
            let book_count =
                db_count.unwrap_or_else(|| count_ebooks(root, &["epub", "fb2", "pdf"], 4));
            return Some(DeviceInfo {
                id: drive_id,
                name: "PocketBook".to_string(),
                kind: DeviceKind::Pocketbook,
                mount_path: mount_str,
                connected: true,
                saved: false,
                format: "EPUB".to_string(),
                firmware: String::new(),
                serial: String::new(),
                free_bytes,
                total_bytes,
                book_count,
                highlight_count: 0,
                has_koreader: root.join("applications").join("koreader.app").exists()
                    || root.join("koreader").exists(),
                kobo_health: None,
            });
        }

        let has_kr = root.join("koreader").exists();
        let has_android = root.join("Android").exists() || root.join("Boox").exists();
        if has_kr || (root.join("Books").exists() && has_android) {
            let (free_bytes, total_bytes) = self.scanner.volume_space(root);
            let kind = if has_android && !has_kr {
                DeviceKind::Android
            } else {
                DeviceKind::Koreader
            };
            let name = if root.join("Boox").exists() {
                "Boox".to_string()
            } else if kind == DeviceKind::Android {
                "Android eReader".to_string()
            } else {
                "KOReader Device".to_string()
            };
            let books_dir = if root.join("Books").exists() {
                root.join("Books")
            } else {
                root.to_path_buf()
            };
            let book_count = count_ebooks(&books_dir, &["epub", "pdf", "fb2", "mobi"], 4);
            return Some(DeviceInfo {
                id: drive_id,
                name,
                kind,
                mount_path: mount_str,
                connected: true,
                saved: false,
                format: "EPUB".to_string(),
                firmware: String::new(),
                serial: String::new(),
                free_bytes,
                total_bytes,
                book_count,
                highlight_count: 0,
                has_koreader: has_kr,
                kobo_health: None,
            });
        }

        None
    }

    fn build_saved_device_info(&self, saved: &SavedDevice) -> DeviceInfo {
        let path = Path::new(&saved.path);
        let connected = path.exists();

        if connected
            && saved.kind == DeviceKind::Kobo
            && path.join(".kobo").join("KoboReader.sqlite").exists()
        {
            let space = self.scanner.volume_space(path);
            if let Ok(k) = self.kobo.detect_at(path, space) {
                return DeviceInfo {
                    id: saved.id.clone(),
                    name: saved.name.clone(),
                    kind: DeviceKind::Kobo,
                    mount_path: saved.path.clone(),
                    connected: true,
                    saved: true,
                    format: "KEPUB".to_string(),
                    firmware: k.firmware,
                    serial: k.serial,
                    free_bytes: k.free_bytes,
                    total_bytes: k.total_bytes,
                    book_count: k.health.sideloaded_books.max(0) as usize,
                    highlight_count: k.health.highlight_count.max(0) as usize,
                    has_koreader: path.join(".adds").join("koreader").exists(),
                    kobo_health: Some(k.health),
                };
            }
        }

        if connected && saved.kind == DeviceKind::Kindle {
            let (_fallback, firmware) = read_kindle_version(path);
            let (free_bytes, total_bytes) = self.scanner.volume_space(path);
            let docs = path.join("documents");
            let search_root = if docs.exists() { docs.as_path() } else { path };
            let book_count =
                count_ebooks(search_root, &["azw3", "mobi", "kfx", "epub", "pdf"], 4);
            let clippings_path = docs.join("My Clippings.txt");
            let highlight_count = if clippings_path.exists() {
                self.highlights
                    .parse_kindle_clippings(&clippings_path.to_string_lossy())
                    .map(|v| v.len())
                    .unwrap_or(0)
            } else {
                0
            };
            return DeviceInfo {
                id: saved.id.clone(),
                name: saved.name.clone(),
                kind: DeviceKind::Kindle,
                mount_path: saved.path.clone(),
                connected: true,
                saved: true,
                format: "EPUB".to_string(),
                firmware,
                serial: String::new(),
                free_bytes,
                total_bytes,
                book_count,
                highlight_count,
                has_koreader: path.join("koreader").exists(),
                kobo_health: None,
            };
        }

        let (free_bytes, total_bytes) = if connected {
            self.scanner.volume_space(path)
        } else {
            (0, 0)
        };
        let book_count = if connected {
            count_ebooks(path, &["epub", "kepub", "azw3", "mobi", "fb2", "pdf"], 4)
        } else {
            0
        };
        let has_koreader = connected
            && (path.join("koreader").exists()
                || WalkDir::new(path)
                    .max_depth(3)
                    .into_iter()
                    .filter_map(|e| e.ok())
                    .any(|e| {
                        e.path()
                            .file_name()
                            .and_then(|n| n.to_str())
                            .map(|n| n.ends_with(".sdr"))
                            .unwrap_or(false)
                    }));

        DeviceInfo {
            id: saved.id.clone(),
            name: saved.name.clone(),
            kind: saved.kind,
            mount_path: saved.path.clone(),
            connected,
            saved: true,
            format: if saved.kind == DeviceKind::Kobo {
                "KEPUB".to_string()
            } else {
                "EPUB".to_string()
            },
            firmware: String::new(),
            serial: String::new(),
            free_bytes,
            total_bytes,
            book_count,
            highlight_count: 0,
            has_koreader,
            kobo_health: None,
        }
    }

    pub fn detect_devices(&self) -> AppResult<Vec<DeviceInfo>> {
        let mut devices = Vec::new();
        let mut seen_paths: HashSet<String> = HashSet::new();

        for mount in self.scanner.list_candidate_mounts() {
            if let Some(info) = self.classify_mount(&mount) {
                seen_paths.insert(
                    info.mount_path
                        .trim_end_matches(&['\\', '/'][..])
                        .to_lowercase(),
                );
                devices.push(info);
            }
        }

        for saved in self.saved_store.load() {
            let key = saved.path.trim_end_matches(&['\\', '/'][..]).to_lowercase();
            if seen_paths.contains(&key) {
                continue;
            }
            devices.push(self.build_saved_device_info(&saved));
        }

        Ok(devices)
    }

    pub fn add_saved_device(
        &self,
        name: String,
        kind: DeviceKind,
        path: String,
    ) -> AppResult<Vec<DeviceInfo>> {
        let clean_name = name.trim();
        let clean_path = path.trim();
        if clean_name.is_empty() {
            return Err(AppError::Validation("Device name is required.".into()));
        }
        if clean_path.is_empty() {
            return Err(AppError::Validation(
                "Device folder path is required.".into(),
            ));
        }
        if !Path::new(clean_path).exists() {
            return Err(AppError::NotFound(format!(
                "Folder does not exist: {clean_path}"
            )));
        }

        let mut list = self.saved_store.load();
        let key = clean_path.trim_end_matches(&['\\', '/'][..]).to_lowercase();
        if !list
            .iter()
            .any(|d| d.path.trim_end_matches(&['\\', '/'][..]).to_lowercase() == key)
        {
            list.push(SavedDevice {
                id: format!("saved:{}", Uuid::new_v4()),
                name: clean_name.to_string(),
                kind,
                path: clean_path.to_string(),
            });
            self.saved_store.save(&list)?;
        }

        self.detect_devices()
    }

    pub fn remove_saved_device(&self, id: String) -> AppResult<Vec<DeviceInfo>> {
        let mut list = self.saved_store.load();
        list.retain(|d| d.id != id);
        self.saved_store.save(&list)?;
        self.detect_devices()
    }

    pub fn eject_device(&self, mount_path: &str) -> AppResult<()> {
        let trimmed = mount_path.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("Invalid mount path.".into()));
        }
        self.ejector.eject(Path::new(trimmed))
    }

    pub fn scan_device_only_books(
        &self,
        _kind: DeviceKind,
        mount_path: &str,
    ) -> AppResult<Vec<DeviceOnlyBook>> {
        let mount = Path::new(mount_path);
        if !mount.exists() {
            return Err(AppError::NotFound(format!(
                "Device path not available: {mount_path}"
            )));
        }

        let lib = self.library.get_library()?;
        let local_titles: HashSet<String> = lib.books.iter().map(|b| norm_key(&b.title)).collect();

        let mut found = Vec::new();
        let mut seen_files: HashSet<String> = HashSet::new();
        for entry in WalkDir::new(mount)
            .max_depth(5)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            let path_str = p.to_string_lossy();
            if path_str.contains(".kobo")
                || path_str.contains(".sdr")
                || path_str.contains("koreader")
            {
                continue;
            }
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let lower = name.to_lowercase();
            let format = if lower.ends_with(".kepub.epub") {
                "KEPUB"
            } else if lower.ends_with(".epub") {
                "EPUB"
            } else {
                continue;
            };
            let raw_stem = if format == "KEPUB" {
                &name[..name.len() - ".kepub.epub".len()]
            } else {
                &name[..name.len() - ".epub".len()]
            };
            let title_guess = raw_stem.split(" - ").next().unwrap_or(raw_stem).trim();
            let norm = norm_key(title_guess);
            if norm.is_empty() || local_titles.contains(&norm) || seen_files.contains(&norm) {
                continue;
            }
            seen_files.insert(norm);
            let file_size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            found.push(DeviceOnlyBook {
                title: title_guess.to_string(),
                path: p.to_string_lossy().into_owned(),
                file_size,
                format: format.to_string(),
            });
        }

        found.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        Ok(found)
    }

    pub fn import_books_from_device(&self, paths: Vec<String>) -> AppResult<ImportResult> {
        self.library.import_epubs(paths)
    }

    pub fn detect_kobo(&self) -> AppResult<Option<KoboDeviceInfo>> {
        for mount in self.scanner.list_candidate_mounts() {
            if mount.join(".kobo").join("KoboReader.sqlite").exists() {
                let space = self.scanner.volume_space(&mount);
                return self.kobo.detect_at(&mount, space).map(Some);
            }
        }
        Ok(None)
    }

    pub fn list_kobo_db_backups(&self) -> AppResult<Vec<DbBackupItem>> {
        self.kobo.list_backups()
    }

    pub fn get_kobo_db_backups_dir(&self) -> AppResult<String> {
        Ok(self.kobo.backups_dir()?.to_string_lossy().into_owned())
    }

    pub fn check_kobo_health(&self, mount_path: &str) -> AppResult<KoboHealthReport> {
        self.kobo.check_health(Path::new(mount_path))
    }

    pub fn backup_kobo_db(&self, mount_path: &str) -> AppResult<String> {
        self.kobo.backup_db(Path::new(mount_path))
    }

    pub fn repair_kobo_db(&self, mount_path: &str) -> AppResult<RepairResult> {
        self.kobo.repair_db(Path::new(mount_path))
    }

    pub fn send_book_to_kobo(&self, mount_path: &str, book_id: &str) -> AppResult<String> {
        let book = self.library.get_book(book_id)?;
        let src_epub = self.library.book_epub_path(book_id)?;
        self.kobo.send_book(Path::new(mount_path), &book, &src_epub)
    }

    pub fn sync_kobo(&self, mount_path: &str) -> AppResult<SyncResult> {
        let lib = self.library.get_library()?;
        let mut books_with_paths: Vec<(Book, PathBuf)> = Vec::with_capacity(lib.books.len());
        for book in lib.books {
            let path = self.library.book_epub_path(&book.id)?;
            books_with_paths.push((book, path));
        }

        let (res, progress_updates) = self
            .kobo
            .sync_library(Path::new(mount_path), &books_with_paths)?;
        for (book_id, pct) in progress_updates {
            let _ = self.library.update_book_progress(&book_id, pct);
        }
        Ok(res)
    }

    pub fn restore_progress_to_kobo(&self, mount_path: &str) -> AppResult<RestoreResult> {
        let lib = self.library.get_library()?;
        let local_progress: Vec<(String, i32)> = lib
            .books
            .into_iter()
            .filter(|b| b.percent_read > 0)
            .map(|b| (b.title, b.percent_read))
            .collect();
        self.kobo
            .restore_progress(Path::new(mount_path), &local_progress)
    }

    pub fn sync_device(
        &self,
        _device_id: &str,
        kind: DeviceKind,
        mount_path: &str,
    ) -> AppResult<DeviceSyncResult> {
        let mount = Path::new(mount_path);
        if !mount.exists() {
            return Err(AppError::NotFound(format!(
                "Device path not available: {mount_path}"
            )));
        }

        if kind == DeviceKind::Kobo {
            let res = self.sync_kobo(mount_path)?;
            return Ok(DeviceSyncResult {
                device_name: "Kobo".to_string(),
                sent_books: res.sent_books,
                updated_collections: res.updated_collections,
                pulled_progress: res.pulled_progress,
                backup_path: Some(res.backup_path),
                warnings: res.warnings,
            });
        }

        let lib = self.library.get_library()?;
        let out_root = target_root_for(kind, mount);
        fs::create_dir_all(&out_root)
            .map_err(|e| AppError::Io(format!("Failed to create target folder {out_root:?}: {e}")))?;

        let mut existing_files: HashSet<String> = HashSet::new();
        for entry in WalkDir::new(mount)
            .max_depth(4)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.path().is_file() {
                if let Some(name) = entry.path().file_name().and_then(|n| n.to_str()) {
                    let lower = name.to_lowercase();
                    if lower.ends_with(".epub")
                        || lower.ends_with(".azw3")
                        || lower.ends_with(".mobi")
                    {
                        existing_files.insert(norm_key(name));
                    }
                }
            }
        }

        let mut sent_books = 0usize;
        let mut warnings = Vec::new();
        for book in &lib.books {
            let author_dir = sanitize_filename(book.authors.split(',').next().unwrap_or("Author"));
            let fname = format!(
                "{} - {}.epub",
                sanitize_filename(&book.title),
                sanitize_filename(&book.authors)
            );
            let expected_norm = norm_key(&fname);
            let title_prefix = norm_key(&sanitize_filename(&book.title));

            let already_present = existing_files.contains(&expected_norm)
                || (title_prefix.len() > 4
                    && existing_files.iter().any(|f| f.starts_with(&title_prefix)));
            if already_present {
                continue;
            }
            let Ok(src) = self.library.book_epub_path(&book.id) else {
                continue;
            };
            if !src.exists() {
                warnings.push(format!("EPUB missing for '{}'", book.title));
                continue;
            }

            let dst_dir = out_root.join(author_dir);
            if let Err(e) = fs::create_dir_all(&dst_dir) {
                warnings.push(format!("Cannot create folder for '{}': {e}", book.title));
                continue;
            }
            let dst = dst_dir.join(&fname);
            match fs::copy(&src, &dst) {
                Ok(_) => {
                    sent_books += 1;
                    existing_files.insert(expected_norm);
                }
                Err(e) => warnings.push(format!("Copy failed for '{}': {e}", book.title)),
            }
        }

        let mut pulled_progress = 0usize;
        for (title_norm, pct) in scan_koreader_sdr_progress(mount) {
            if self
                .library
                .update_book_progress_if_higher(&title_norm, pct)
                .unwrap_or(false)
            {
                pulled_progress += 1;
            }
        }

        if kind == DeviceKind::Pocketbook {
            if let Some((_count, rows)) = inspect_pocketbook_db(mount) {
                for (title, pct) in rows {
                    if self
                        .library
                        .update_book_progress_if_higher(&norm_key(&title), pct)
                        .unwrap_or(false)
                    {
                        pulled_progress += 1;
                    }
                }
            }
        }

        let device_label = match kind {
            DeviceKind::Kindle => "Kindle",
            DeviceKind::Pocketbook => "PocketBook",
            DeviceKind::Koreader => "KOReader",
            DeviceKind::Android => "Android",
            DeviceKind::Folder => "Folder",
            DeviceKind::Kobo => "Kobo",
        };

        Ok(DeviceSyncResult {
            device_name: device_label.to_string(),
            sent_books,
            updated_collections: 0,
            pulled_progress,
            backup_path: None,
            warnings,
        })
    }

    pub fn send_book_to_device(
        &self,
        kind: DeviceKind,
        mount_path: &str,
        book_id: &str,
    ) -> AppResult<String> {
        if kind == DeviceKind::Kobo {
            return self.send_book_to_kobo(mount_path, book_id);
        }

        let mount = Path::new(mount_path);
        if !mount.exists() {
            return Err(AppError::NotFound(format!(
                "Device path not available: {mount_path}"
            )));
        }

        let book = self.library.get_book(book_id)?;
        let src = self.library.book_epub_path(book_id)?;
        if !src.exists() {
            return Err(AppError::NotFound(format!(
                "EPUB file missing for '{}'",
                book.title
            )));
        }

        let author_dir = sanitize_filename(book.authors.split(',').next().unwrap_or("Author"));
        let fname = format!(
            "{} - {}.epub",
            sanitize_filename(&book.title),
            sanitize_filename(&book.authors)
        );
        let dst_dir = target_root_for(kind, mount).join(author_dir);
        fs::create_dir_all(&dst_dir)
            .map_err(|e| AppError::Io(format!("Failed to create folder: {e}")))?;
        let dst = dst_dir.join(fname);
        fs::copy(&src, &dst).map_err(|e| AppError::Io(format!("Failed to copy EPUB: {e}")))?;
        Ok(dst.to_string_lossy().into_owned())
    }
}
