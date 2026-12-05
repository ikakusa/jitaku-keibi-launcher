use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    account::ManifestServer, app_data::get_instances_path, instances::{Server, ServersResponse},
};

pub mod account;
pub mod app_data;
pub mod config;
pub mod instances;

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

#[tauri::command]
fn get_active_servers() -> ServersResponse {
    tauri::async_runtime::block_on(async { instances::get_active_servers().await }).unwrap()
}

#[tauri::command]
fn get_pack_date(server: instances::Server) -> Result<String, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }
    let base_dir = get_instances_path()
        .map_err(|_| "ベースディレクトリの取得に失敗しました")?
        .join(server.id.unwrap());
    let base_exist =
        fs::exists(&base_dir).map_err(|_| "インスタンスのディレクトリが存在しません")?;
    if !base_exist {
        return Err("ベースが存在しません".to_string());
    }

    let data = fs::read_to_string(&base_dir).map_err(|_| "pack.txtが開けませんでした")?;

    Ok(data)
}

#[tauri::command]
async fn get_total_mods(server: Server) -> Result<i32, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }

    if let Ok(json) = reqwest::get("https://zitaku-keibi.com/api/manifest")
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<ManifestServer>>()
        .await
    {
        if let Some(server) = json.iter().find(|s| s.r#type == server.id.clone().unwrap()) {
            return Ok(server.mods.len() as i32);
        }
    }

    Err("Modの個数の取得に失敗".to_string())
}

#[tauri::command]
fn is_instance_installed(server: instances::Server) -> Result<bool, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }
    let base_dir = get_instances_path()
        .map_err(|_| "インスタンスのディレクトリ取得に失敗しました")?
        .join(server.id.unwrap());
    let base_exist = fs::exists(&base_dir).unwrap_or(false);
    if !base_exist {
        return Ok(false);
    }

    match fs::read_to_string(&base_dir.join("pack.txt")) {
        Ok(_) => {}
        Err(_) => {
            return Ok(false);
        }
    };

    match fs::read_to_string(&base_dir.join("version.txt")) {
        Ok(_) => {
            return Ok(true);
        }
        Err(_) => {
            return Ok(false);
        }
    };
}

#[derive(Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub path: PathBuf,
    pub name: String,
}

#[tauri::command]
fn get_instance_path(server: instances::Server) -> Result<PathBuf, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }

    if !is_instance_installed(server.clone())? {
        return Err("インスタンスがインストールされていません".to_string());
    }

    let base_dir = get_instances_path()
        .map_err(|_| "インスタンスのディレクトリ取得に失敗しました")?
        .join(server.id.unwrap());

    Ok(base_dir)
}

#[tauri::command]
fn get_installed_mods(server: instances::Server) -> Result<Vec<InstalledMod>, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }
    if !is_instance_installed(server.clone())? {
        return Err("インスタンスがインストールされていません".to_string());
    }

    let mods_dir = get_instance_path(server.clone())?.join("mods");
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }

    let names = fs::read_dir(mods_dir)
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_type().map(|ft| ft.is_file()).unwrap_or(false)
                && entry
                    .path()
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("jar"))
        })
        .map(|entry| {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            InstalledMod { path, name }
        })
        .collect();

    Ok(names)
}

#[tauri::command]
fn need_update(server: instances::Server, version: String) -> Result<bool, String> {
    if server.id.is_none() {
        return Err("サーバーidが指定されていません".to_string());
    }
    if !is_instance_installed(server.clone())? {
        return Ok(true);
    }
    let base_dir = get_instances_path()
        .map_err(|_| "インスタンスのディレクトリ取得に失敗しました")?
        .join(server.id.unwrap());
    let base_exist = fs::exists(&base_dir).unwrap_or(true);
    if !base_exist {
        return Ok(true);
    }

    if !fs::exists(&base_dir.join("mods")).unwrap_or(false) {
        return Ok(true);
    }

    match fs::read_to_string(&base_dir.join("pack.txt")) {
        Ok(data) => {
            if data != server.pack.unwrap() {
                return Ok(true);
            }
        }
        Err(_) => {
            return Ok(true);
        }
    };

    match fs::read_to_string(&base_dir.join("version.txt")) {
        Ok(data) => {
            if data != version {
                return Ok(true);
            }
        }
        Err(_) => {
            return Ok(true);
        }
    };
    Ok(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_appdata_path,
            get_config,
            get_active_servers,
            is_instance_installed,
            account::add_microsoft_account,
            account::list_accounts,
            account::get_active_account,
            account::download_instance,
            account::launch_instance,
            get_pack_date,
            need_update,
            get_installed_mods,
            get_total_mods
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
