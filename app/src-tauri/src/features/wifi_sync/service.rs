use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use crate::features::library::service::LibraryService;
use crate::features::wifi_sync::models::{WifiProgressRecord, WifiServerStatus};
use crate::features::wifi_sync::ports::KosyncProgressStore;
use crate::features::wifi_sync::server::{detect_lan_ip, spawn_http_server};
use crate::shared::epub::ports::EpubEngine;
use crate::shared::error::{AppError, AppResult};

struct RunningHandle {
    running: bool,
    port: u16,
    stop: Option<Arc<AtomicBool>>,
    thread: Option<JoinHandle<()>>,
}

pub struct WifiSyncService {
    library: Arc<LibraryService>,
    epub: Arc<dyn EpubEngine>,
    progress_store: Arc<dyn KosyncProgressStore>,
    handle: Mutex<RunningHandle>,
}

impl WifiSyncService {
    pub fn new(
        library: Arc<LibraryService>,
        epub: Arc<dyn EpubEngine>,
        progress_store: Arc<dyn KosyncProgressStore>,
    ) -> Self {
        Self {
            library,
            epub,
            progress_store,
            handle: Mutex::new(RunningHandle {
                running: false,
                port: 8787,
                stop: None,
                thread: None,
            }),
        }
    }

    fn build_status(&self, running: bool, port: u16) -> WifiServerStatus {
        let lan_ip = detect_lan_ip();
        let base = format!("http://{lan_ip}:{port}");
        let mut synced_items: Vec<WifiProgressRecord> =
            self.progress_store.load().into_values().collect();
        synced_items.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

        WifiServerStatus {
            running,
            port,
            lan_ip,
            web_url: format!("{base}/"),
            opds_url: format!("{base}/opds"),
            kosync_url: base,
            synced_items,
        }
    }

    pub fn status(&self) -> AppResult<WifiServerStatus> {
        let guard = self
            .handle
            .lock()
            .map_err(|_| AppError::Internal("Server lock poisoned".into()))?;
        Ok(self.build_status(guard.running, guard.port))
    }

    pub fn start(&self, port: u16) -> AppResult<WifiServerStatus> {
        self.start_on("0.0.0.0", port)
    }

    pub fn start_on(&self, host: &str, port: u16) -> AppResult<WifiServerStatus> {
        let mut guard = self
            .handle
            .lock()
            .map_err(|_| AppError::Internal("Server lock poisoned".into()))?;
        if guard.running {
            return Ok(self.build_status(true, guard.port));
        }

        let (bound_port, stop, thread) = spawn_http_server(
            &format!("{host}:{port}"),
            Arc::clone(&self.library),
            Arc::clone(&self.epub),
            Arc::clone(&self.progress_store),
        )?;
        guard.running = true;
        guard.port = bound_port;
        guard.stop = Some(stop);
        guard.thread = Some(thread);
        Ok(self.build_status(true, bound_port))
    }

    pub fn stop(&self) -> AppResult<WifiServerStatus> {
        let mut guard = self
            .handle
            .lock()
            .map_err(|_| AppError::Internal("Server lock poisoned".into()))?;
        if let Some(stop) = guard.stop.take() {
            stop.store(true, Ordering::Relaxed);
        }
        if let Some(thread) = guard.thread.take() {
            let _ = thread.join();
        }
        guard.running = false;
        Ok(self.build_status(false, guard.port))
    }
}

impl Drop for WifiSyncService {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}
