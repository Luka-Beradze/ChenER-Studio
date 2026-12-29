#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod workbook;
use tauri::Manager;

fn smoke_test() -> bool {
    std::env::args().any(|a| a == "--smoke-test")
}

#[tauri::command]
fn load_workbook(app: tauri::AppHandle) -> Result<Option<String>, String> {
    if smoke_test() {
        return Ok(None);
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    workbook::load(&dir).map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_workbook(app: tauri::AppHandle, data: String) -> Result<(), String> {
    if smoke_test() {
        let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
        workbook::save(dir.path(), &data).map_err(|e| e.to_string())?;
        let restored = workbook::load(dir.path()).map_err(|e| e.to_string())?;
        app.exit(if restored == Some(data) { 0 } else { 1 });
        return Ok(());
    }
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    tauri::async_runtime::spawn_blocking(move || workbook::save(&dir, &data))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![load_workbook, save_workbook])
        .run(tauri::generate_context!())
        .expect("Could not start ChenER Studio");
}
