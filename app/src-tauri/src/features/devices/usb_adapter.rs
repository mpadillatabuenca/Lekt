use std::path::{Path, PathBuf};

use crate::features::devices::ports::{DeviceEjector, VolumeScanner};
use crate::shared::error::{AppError, AppResult};

#[derive(Debug, Default, Clone)]
pub struct OsVolumeScanner;

impl OsVolumeScanner {
    pub fn new() -> Self {
        Self
    }
}

impl VolumeScanner for OsVolumeScanner {
    fn list_candidate_mounts(&self) -> Vec<PathBuf> {
        #[cfg(target_os = "windows")]
        {
            let mut out = Vec::new();
            for letter in b'D'..=b'Z' {
                let root = PathBuf::from(format!("{}:\\", letter as char));
                if root.exists() {
                    out.push(root);
                }
            }
            out
        }
        #[cfg(target_os = "macos")]
        {
            let mut out = Vec::new();
            if let Ok(entries) = std::fs::read_dir("/Volumes") {
                for e in entries.filter_map(|x| x.ok()) {
                    out.push(e.path());
                }
            }
            out
        }
        #[cfg(target_os = "linux")]
        {
            let mut out = Vec::new();
            let mut bases = vec![PathBuf::from("/mnt")];
            if let Ok(user) = std::env::var("USER") {
                bases.push(PathBuf::from(format!("/media/{user}")));
                bases.push(PathBuf::from(format!("/run/media/{user}")));
            }
            for base in bases {
                if let Ok(entries) = std::fs::read_dir(&base) {
                    for e in entries.filter_map(|x| x.ok()) {
                        out.push(e.path());
                    }
                }
            }
            out
        }
    }

    fn volume_space(&self, mount: &Path) -> (u64, u64) {
        #[cfg(target_os = "windows")]
        {
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;

            extern "system" {
                fn GetDiskFreeSpaceExW(
                    lp_directory_name: *const u16,
                    lp_free_bytes_available_to_caller: *mut u64,
                    lp_total_number_of_bytes: *mut u64,
                    lp_total_number_of_free_bytes: *mut u64,
                ) -> i32;
            }

            let mount_str = mount.to_string_lossy();
            let wide: Vec<u16> = OsStr::new(mount_str.as_ref())
                .encode_wide()
                .chain(Some(0))
                .collect();
            let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
            let ok =
                unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) };
            if ok != 0 {
                (free, total)
            } else {
                (0, 0)
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = mount;
            (0, 0)
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct OsDeviceEjector;

impl OsDeviceEjector {
    pub fn new() -> Self {
        Self
    }
}

impl DeviceEjector for OsDeviceEjector {
    fn eject(&self, mount_path: &Path) -> AppResult<()> {
        let trimmed = mount_path.to_string_lossy();
        let trimmed = trimmed.trim();
        if trimmed.is_empty() {
            return Err(AppError::Validation("Invalid mount path.".into()));
        }
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            use std::process::Command;
            let drive = trimmed.trim_end_matches('\\').replace('\'', "''");
            let script = format!(
                "$s = New-Object -ComObject Shell.Application; \
                 $item = $s.Namespace(17).ParseName('{drive}'); \
                 if (-not $item) {{ throw 'Drive not found' }}; \
                 $item.InvokeVerb('Eject')"
            );
            let output = Command::new("powershell.exe")
                .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", &script])
                .creation_flags(0x08000000)
                .output()
                .map_err(|e| AppError::Device(format!("Failed to eject drive: {e}")))?;
            if !output.status.success() {
                let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
                return Err(AppError::Device(if err.is_empty() {
                    "Could not eject device. Close any open files and try again.".into()
                } else {
                    format!("Eject failed: {err}")
                }));
            }
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            use std::process::Command;
            let output = Command::new("diskutil")
                .args(["eject", trimmed])
                .output()
                .map_err(|e| AppError::Device(format!("Failed to eject volume: {e}")))?;
            if !output.status.success() {
                return Err(AppError::Device(
                    String::from_utf8_lossy(&output.stderr).trim().to_string(),
                ));
            }
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            use std::process::Command;
            let output = Command::new("umount")
                .arg(trimmed)
                .output()
                .map_err(|e| AppError::Device(format!("Failed to unmount volume: {e}")))?;
            if !output.status.success() {
                return Err(AppError::Device(
                    String::from_utf8_lossy(&output.stderr).trim().to_string(),
                ));
            }
            Ok(())
        }
    }
}
