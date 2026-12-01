//! Venom Victory Launcher — game launcher shell.
//!
//! Pure presentation layer: no filesystem reads outside the app dir, no
//! network calls from this crate (the WebView loads local assets only).
//! Command surface: version string, game-files directory picker persistence,
//! and an app
//! path probe the frontend uses to render its status line.

/// Persist the user-selected game-files directory (settings.json next to the
/// launcher config, per-user local app data). No game files are touched here —
/// the launcher only records the path the user picked.
use tauri::Manager;

#[tauri::command]
fn set_game_dir(app: tauri::AppHandle, dir: String) -> Result<(), String> {
    use std::io::Write;
    let base = app
        .path()
        .app_local_data_dir()
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let mut f = std::fs::File::create(base.join("settings.json")).map_err(|e| e.to_string())?;
    let v = serde_json::json!({ "game_dir": dir });
    serde_json::to_writer(&mut f, &v).map_err(|e| e.to_string())?;
    Ok(())
}

/// Read back the stored game-files directory (empty string when unset).
#[tauri::command]
fn get_game_dir(app: tauri::AppHandle) -> String {
    let base = match app.path().app_local_data_dir() {
        Ok(b) => b,
        Err(_) => return String::new(),
    };
    let raw = match std::fs::read_to_string(base.join("settings.json")) {
        Ok(r) => r,
        Err(_) => return String::new(),
    };
    serde_json::from_str::<serde_json::Value>(&raw)
        .ok()
        .and_then(|v| v.get("game_dir").and_then(|d| d.as_str().map(String::from)))
        .unwrap_or_default()
}

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({
        "name": env!("CARGO_PKG_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default().plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![app_info, set_game_dir, get_game_dir])
        .run(tauri::generate_context!())
        .expect("error while running launcher");
}
