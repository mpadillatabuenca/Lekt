use std::path::Path;
use std::process::Command;

use crate::features::system::ports::SystemDialogPort;
use crate::shared::error::{AppError, AppResult};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Default, Clone)]
pub struct OsSystemDialogAdapter;

impl OsSystemDialogAdapter {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(target_os = "windows")]
fn ps_escape(s: &str) -> String {
    s.replace('\'', "''")
}

#[cfg(target_os = "windows")]
fn run_powershell_sta(script: &str) -> AppResult<String> {
    let full = format!(
        "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); \
         Add-Type -AssemblyName System.Windows.Forms; \
         [System.Windows.Forms.Application]::EnableVisualStyles(); \
         {script}"
    );
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-Command", &full])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| AppError::Internal(format!("Failed to open Windows picker: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(AppError::Internal(if stderr.is_empty() {
            format!("Picker exited with code {:?}", output.status.code())
        } else {
            format!("Picker error: {stderr}")
        }));
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .trim_end_matches(&['\r', '\n'][..])
        .to_string())
}

impl SystemDialogPort for OsSystemDialogAdapter {
    fn pick_files(
        &self,
        title: String,
        filter_name: String,
        extensions: Vec<String>,
        multiple: bool,
    ) -> AppResult<Vec<String>> {
        #[cfg(target_os = "windows")]
        {
            let pattern = if extensions.is_empty() {
                "*.*".to_string()
            } else {
                extensions
                    .iter()
                    .map(|e| format!("*.{}", e.trim_start_matches('.')))
                    .collect::<Vec<_>>()
                    .join(";")
            };
            let filter = format!("{filter_name} ({pattern})|{pattern}|All files (*.*)|*.*");
            let multiselect = if multiple { "$true" } else { "$false" };
            let script = format!(
                "$owner = New-Object System.Windows.Forms.Form -Property @{{TopMost=$true; ShowInTaskbar=$false; Width=0; Height=0}}; \
                 $dlg = New-Object System.Windows.Forms.OpenFileDialog; \
                 $dlg.Title = '{}'; \
                 $dlg.Filter = '{}'; \
                 $dlg.Multiselect = {}; \
                 try {{ \
                   if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {{ \
                     $dlg.FileNames | ForEach-Object {{ Write-Output $_ }} \
                   }} \
                 }} finally {{ $owner.Dispose(); $dlg.Dispose() }}",
                ps_escape(&title),
                ps_escape(&filter),
                multiselect
            );

            let stdout = run_powershell_sta(&script)?;
            if stdout.is_empty() {
                Ok(Vec::new())
            } else {
                Ok(stdout
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .collect())
            }
        }
        #[cfg(target_os = "macos")]
        {
            let safe_title = title.replace('"', "\\\"");
            let ext_clause = if extensions.is_empty() {
                String::new()
            } else {
                let list = extensions
                    .iter()
                    .map(|e| format!("\"{}\"", e.trim_start_matches('.')))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!(" of type {{{list}}}")
            };
            let multi_clause = if multiple {
                " with multiple selections allowed"
            } else {
                ""
            };
            let script = format!(
                "set chosen to choose file with prompt \"{safe_title}\"{ext_clause}{multi_clause}\n\
                 if class of chosen is list then\n\
                   set out to \"\"\n\
                   repeat with f in chosen\n\
                     set out to out & POSIX path of f & linefeed\n\
                   end repeat\n\
                   return out\n\
                 else\n\
                   return POSIX path of chosen\n\
                 end if"
            );
            let output = Command::new("osascript")
                .args(["-e", &script])
                .output()
                .map_err(|e| AppError::Internal(format!("Failed to open macOS picker: {e}")))?;
            if !output.status.success() {
                return Ok(Vec::new());
            }
            Ok(String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect())
        }
        #[cfg(target_os = "linux")]
        {
            let mut cmd = Command::new("zenity");
            cmd.args(["--file-selection", "--title", &title, "--separator", "\n"]);
            if multiple {
                cmd.arg("--multiple");
            }
            if !extensions.is_empty() {
                let pats = extensions
                    .iter()
                    .map(|e| format!("*.{}", e.trim_start_matches('.')))
                    .collect::<Vec<_>>()
                    .join(" ");
                cmd.args(["--file-filter", &format!("{filter_name} | {pats}")]);
            }
            let output = cmd.output().map_err(|e| {
                AppError::Internal(format!(
                    "Failed to open Linux file picker (requires zenity): {e}"
                ))
            })?;
            if !output.status.success() {
                return Ok(Vec::new());
            }
            Ok(String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect())
        }
    }

    fn pick_folder(&self, title: String, default_dir: Option<String>) -> AppResult<Option<String>> {
        #[cfg(target_os = "windows")]
        {
            let init_dir_stmt = default_dir
                .filter(|d| !d.trim().is_empty() && Path::new(d).exists())
                .map(|d| format!("$dlg.InitialDirectory = '{}'; ", ps_escape(&d)))
                .unwrap_or_default();

            let script = format!(
                "$owner = New-Object System.Windows.Forms.Form -Property @{{TopMost=$true; ShowInTaskbar=$false; Width=0; Height=0}}; \
                 $dlg = New-Object System.Windows.Forms.OpenFileDialog; \
                 $dlg.Title = '{}'; \
                 $dlg.ValidateNames = $false; \
                 $dlg.CheckFileExists = $false; \
                 $dlg.CheckPathExists = $true; \
                 $dlg.FileName = 'Select folder'; \
                 {} \
                 try {{ \
                   if ($dlg.ShowDialog($owner) -eq [System.Windows.Forms.DialogResult]::OK) {{ \
                     $selected = Split-Path -Path $dlg.FileName -Parent; \
                     if ($selected) {{ Write-Output $selected }} \
                   }} \
                 }} finally {{ $owner.Dispose(); $dlg.Dispose() }}",
                ps_escape(&title),
                init_dir_stmt
            );

            let stdout = run_powershell_sta(&script)?;
            let trimmed = stdout.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = default_dir;
            let safe_title = title.replace('"', "\\\"");
            let script = format!("POSIX path of (choose folder with prompt \"{safe_title}\")");
            let output = Command::new("osascript")
                .args(["-e", &script])
                .output()
                .map_err(|e| {
                    AppError::Internal(format!("Failed to open macOS folder picker: {e}"))
                })?;
            if !output.status.success() {
                return Ok(None);
            }
            let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Ok(if out.is_empty() { None } else { Some(out) })
        }
        #[cfg(target_os = "linux")]
        {
            let _ = default_dir;
            let output = Command::new("zenity")
                .args(["--file-selection", "--directory", "--title", &title])
                .output()
                .map_err(|e| {
                    AppError::Internal(format!(
                        "Failed to open Linux folder picker (requires zenity): {e}"
                    ))
                })?;
            if !output.status.success() {
                return Ok(None);
            }
            let out = String::from_utf8_lossy(&output.stdout).trim().to_string();
            Ok(if out.is_empty() { None } else { Some(out) })
        }
    }

    fn open_folder(&self, path: String) -> AppResult<()> {
        let p = Path::new(&path);
        if !p.exists() {
            return Err(AppError::NotFound(format!("Folder does not exist: {path}")));
        }
        #[cfg(target_os = "windows")]
        {
            Command::new("explorer.exe")
                .arg(&path)
                .spawn()
                .map_err(|e| AppError::Io(format!("Failed to open folder: {e}")))?;
            Ok(())
        }
        #[cfg(target_os = "macos")]
        {
            Command::new("open")
                .arg(&path)
                .spawn()
                .map_err(|e| AppError::Io(format!("Failed to open folder: {e}")))?;
            Ok(())
        }
        #[cfg(target_os = "linux")]
        {
            Command::new("xdg-open")
                .arg(&path)
                .spawn()
                .map_err(|e| AppError::Io(format!("Failed to open folder: {e}")))?;
            Ok(())
        }
    }
}
