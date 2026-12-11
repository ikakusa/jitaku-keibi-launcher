use std::fs;
use std::path::PathBuf;

use crate::AppClient;
use crate::config;
use anyhow_tauri::TAResult;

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

#[tauri::command]
pub fn set_config(data: config::Config) -> TAResult<()> {
    let mut config = AppClient::get().config.lock().unwrap();
    *config = data;
    config.write_to_file()?;
    Ok(())
}

#[tauri::command]
pub fn set_instance_path(data: String) -> TAResult<()> {
    let mut config = AppClient::get().config.lock().unwrap();
    let path = PathBuf::from(data);
    let path_old = config.instances_path.clone();
    let changed = config.instances_path != path;
    config.instances_path = path.clone();
    config.write_to_file()?;
    if changed && let Ok(read_dir) = fs::read_dir(path_old) {
        for entry in read_dir.flatten() {
            let _ = fs::rename(entry.path(), path.join(entry.file_name()));
        }
    }
    Ok(())
}
