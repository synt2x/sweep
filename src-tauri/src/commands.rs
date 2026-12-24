use crate::cleaner::{self, CategoryDef, CleanResult, ProgressEvent, ScanResult};
use crate::settings::{self, Settings};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    pub busy: AtomicBool,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            busy: AtomicBool::new(false),
        }
    }
}

#[tauri::command]
pub fn get_categories() -> Vec<CategoryDef> {
    cleaner::category_defs()
}

#[tauri::command]
pub fn get_settings_cmd() -> Settings {
    settings::load()
}

#[tauri::command]
pub fn save_settings_cmd(settings: Settings) -> Result<(), String> {
    settings::save(&settings)
}

#[tauri::command]
pub fn is_admin() -> bool {
    cleaner::is_elevated()
}

#[tauri::command]
pub fn get_app_info() -> serde_json::Value {
    serde_json::json!({
        "name": "Rinse",
        "version": env!("CARGO_PKG_VERSION"),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
    })
}

#[tauri::command]
pub async fn scan_categories(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<ScanResult, String> {
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("A scan/clean is already running".to_string());
    }
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        cleaner::scan(&ids, move |p: ProgressEvent| {
            let _ = app_clone.emit("operation-progress", p);
        })
    })
    .await;
    state.busy.store(false, Ordering::SeqCst);
    match result {
        Ok(r) => Ok(r),
        Err(e) => Err(format!("Scan task failed: {e}")),
    }
}

#[tauri::command]
pub async fn clean_categories(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<CleanResult, String> {
    if state.busy.swap(true, Ordering::SeqCst) {
        return Err("A scan/clean is already running".to_string());
    }
    let app_clone = app.clone();
    let result = tauri::async_runtime::spawn_blocking(move || {
        cleaner::clean(&ids, move |p: ProgressEvent| {
            let _ = app_clone.emit("operation-progress", p);
        })
    })
    .await;
    state.busy.store(false, Ordering::SeqCst);
    match result {
        Ok(r) => {
            let _ = app.emit("operation-finished", serde_json::json!({"ok": true}));
            Ok(r)
        }
        Err(e) => Err(format!("Clean task failed: {e}")),
    }
}

#[tauri::command]
pub fn open_settings_folder() -> Result<(), String> {
    let dir = directories::BaseDirs::new()
        .map(|b| b.data_local_dir().join("Rinse"))
        .ok_or_else(|| "No settings dir".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    open::that(dir).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn open_url(url: String) -> Result<(), String> {
    open::that(url).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restart_as_admin(app: AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use windows::core::PCWSTR;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::Shell::ShellExecuteW;
        use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let exe_w: Vec<u16> = OsStr::new(&exe)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let verb: Vec<u16> = OsStr::new("runas")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let cwd = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
        let cwd_w: Vec<u16> = OsStr::new(&cwd)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let result = unsafe {
            ShellExecuteW(
                Some(HWND::default()),
                PCWSTR(verb.as_ptr()),
                PCWSTR(exe_w.as_ptr()),
                PCWSTR::null(),
                PCWSTR(cwd_w.as_ptr()),
                SW_SHOWNORMAL,
            )
        };
        // ShellExecuteW returns > 32 on success
        if (result.0 as isize) <= 32 {
            return Err("Failed to elevate (user cancelled or error)".to_string());
        }
        app.exit(0);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Only supported on Windows".to_string())
    }
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    Ok(())
}
