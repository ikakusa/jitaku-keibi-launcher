use crate::AppClient;
use crate::config;

#[tauri::command]
pub fn get_config() -> config::Config {
    let cfg = AppClient::get().config.lock().unwrap();
    cfg.clone()
}

#[tauri::command]
pub fn get_appdata_path() -> String {
    AppClient::get()
        .config
        .lock()
        .unwrap()
        .appdata
        .to_string_lossy()
        .into_owned()
}