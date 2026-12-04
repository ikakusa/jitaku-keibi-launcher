pub mod app_data;
pub mod config;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn get_appdata_path() -> String {
    config::get()
        .clone()
        .appdata
        .to_str()
        .unwrap_or("")
        .to_string()
}

#[tauri::command]
fn get_config() -> config::Config {
    config::get().clone()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_appdata_path, get_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
