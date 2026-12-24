mod cleaner;
mod commands;
mod settings;

use commands::AppState;
use settings::Settings;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

fn load_settings() -> Settings {
    settings::load()
}

fn apply_autostart(app: &tauri::AppHandle, enabled: bool) {
    use tauri_plugin_autostart::ManagerExt;
    let autolaunch = app.autolaunch();
    let _ = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
}

fn shortcut_from_settings(s: &Settings) -> Option<Shortcut> {
    if !s.hotkey.enabled {
        return None;
    }
    let mut mods = Modifiers::empty();
    if s.hotkey.ctrl {
        mods |= Modifiers::CONTROL;
    }
    if s.hotkey.alt {
        mods |= Modifiers::ALT;
    }
    if s.hotkey.shift {
        mods |= Modifiers::SHIFT;
    }
    let code = match s.hotkey.key.to_uppercase().as_str() {
        "A" => Code::KeyA,
        "B" => Code::KeyB,
        "C" => Code::KeyC,
        "D" => Code::KeyD,
        "E" => Code::KeyE,
        "F" => Code::KeyF,
        "G" => Code::KeyG,
        "H" => Code::KeyH,
        "I" => Code::KeyI,
        "J" => Code::KeyJ,
        "K" => Code::KeyK,
        "L" => Code::KeyL,
        "M" => Code::KeyM,
        "N" => Code::KeyN,
        "O" => Code::KeyO,
        "P" => Code::KeyP,
        "Q" => Code::KeyQ,
        "R" => Code::KeyR,
        "S" => Code::KeyS,
        "T" => Code::KeyT,
        "U" => Code::KeyU,
        "V" => Code::KeyV,
        "W" => Code::KeyW,
        "X" => Code::KeyX,
        "Y" => Code::KeyY,
        "Z" => Code::KeyZ,
        "F1" => Code::F1,
        "F2" => Code::F2,
        "F3" => Code::F3,
        "F4" => Code::F4,
        "F5" => Code::F5,
        "F6" => Code::F6,
        "F7" => Code::F7,
        "F8" => Code::F8,
        "F9" => Code::F9,
        "F10" => Code::F10,
        "F11" => Code::F11,
        "F12" => Code::F12,
        "DELETE" | "DEL" => Code::Delete,
        "SPACE" => Code::Space,
        _ => Code::KeyJ,
    };
    Some(Shortcut::new(Some(mods), code))
}

fn register_hotkey(app: &tauri::AppHandle, s: &Settings) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    if let Some(sc) = shortcut_from_settings(s) {
        let _ = gs.register(sc);
    }
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let _ = argv;
            show_main(app);
        }))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        show_main(app);
                        let _ = app.emit("hotkey-triggered", ());
                    }
                })
                .build(),
        )
        .manage(AppState::default())
        .setup(|app| {
            let handle = app.handle().clone();
            let s = load_settings();
            apply_autostart(&handle, s.auto_start);
            register_hotkey(&handle, &s);

            // Tray
            let open_i = MenuItem::with_id(app, "open", "Open Rinse", true, None::<&str>)?;
            let clean_i =
                MenuItem::with_id(app, "clean", "Clean now (recommended)", true, None::<&str>)?;
            let settings_i = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_i, &clean_i, &settings_i, &quit_i])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Rinse")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "clean" => {
                        show_main(app);
                        let _ = app.emit("tray-clean-now", ());
                    }
                    "settings" => {
                        show_main(app);
                        let _ = app.emit("tray-open-settings", ());
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        show_main(app);
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }
            let _tray = tray_builder.build(app)?;

            // Start minimized if requested
            let args: Vec<String> = std::env::args().collect();
            let start_minimized = args.iter().any(|a| a == "--minimized") || s.start_minimized;
            if start_minimized {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let s = load_settings();
                if s.close_to_tray {
                    let _ = window.hide();
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_categories,
            commands::get_settings_cmd,
            commands::save_settings_cmd,
            commands::is_admin,
            commands::get_app_info,
            commands::scan_categories,
            commands::clean_categories,
            commands::open_settings_folder,
            commands::open_url,
            commands::restart_as_admin,
            commands::quit_app,
            commands::show_main_window,
            apply_settings_from_frontend,
        ]);

    builder
        .run(tauri::generate_context!())
        .expect("error while running Rinse");
}

#[tauri::command]
fn apply_settings_from_frontend(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    settings::save(&settings)?;
    apply_autostart(&app, settings.auto_start);
    register_hotkey(&app, &settings);
    Ok(())
}
