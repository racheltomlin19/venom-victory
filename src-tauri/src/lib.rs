//! Venom Victory Launcher — game launcher shell.
//!
//! Pure presentation layer: no filesystem reads outside the app dir, no
//! network calls from this crate (the WebView loads local assets only).
//! Command surface is deliberately minimal — version string and an app
//! path probe the frontend uses to render its status line.

#[tauri::command]
fn app_info() -> serde_json::Value {
    serde_json::json!({
        "name": env!("CARGO_PKG_NAME"),
        "version": env!("CARGO_PKG_VERSION"),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("error while running launcher");
}
