use crate::server::{self};
use crate::types::instances::{Server, ServersResponse};
use crate::types::{self, manifest};
use crate::{AppClient, instances};
use anyhow::anyhow;
use anyhow_tauri::TAResult;
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;

#[tauri::command]
pub async fn get_active_servers() -> TAResult<ServersResponse> {
    let res = server::get_active_servers().await?;
    Ok(res)
}

#[tauri::command]
pub fn get_pack_date(server: Server) -> TAResult<String> {
    let server_id = server
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;
    let base_dir = AppClient::get()
        .get_instances_path()
        .map_err(|_| anyhow!("ベースディレクトリの取得に失敗しました"))?
        .join(server_id);
    let base_exist =
        fs::exists(&base_dir).map_err(|_| anyhow!("インスタンスのディレクトリが存在しません"))?;
    if !base_exist {
        return Err(anyhow!("ベースが存在しません").into());
    }

    let data = fs::read_to_string(&base_dir).map_err(|_| anyhow!("pack.txtが開けませんでした"))?;

    Ok(data)
}

#[tauri::command]
pub async fn get_total_mods(server: Server) -> TAResult<i32> {
    let server_id = server
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;
    if let Ok(json) = AppClient::get()
        .http
        .get("https://zitaku-keibi.com/api/manifest")
        .send()
        .await
        .map_err(|e| anyhow!("リクエストエラー: {}", e.to_string()))?
        .json::<Vec<manifest::ManifestServer>>()
        .await
    {
        if let Some(server) = json.iter().find(|s| s.r#type == server_id) {
            return Ok(server.mods.len() as i32);
        }
    }

    Ok(0)
}

#[tauri::command]
pub fn is_instance_installed(server: Server) -> TAResult<bool> {
    let server_id = server
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;
    let base_dir = AppClient::get()
        .get_instances_path()
        .map_err(|_| anyhow!("インスタンスのディレクトリ取得に失敗しました"))?
        .join(server_id);

    let installed = base_dir.is_dir()
        && base_dir.join("pack.txt").is_file()
        && base_dir.join("version.txt").is_file();
    Ok(installed)
}

#[tauri::command]
pub fn get_instance_path(server: Server) -> TAResult<PathBuf> {
    let server_id = server
        .clone()
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;

    if !is_instance_installed(server.clone())? {
        return Err(anyhow!("インスタンスがインストールされていません").into());
    }

    let base_dir = instances::get_instance_path(server_id)?;
    Ok(base_dir)
}

#[tauri::command]
pub async fn get_installed_mods(server: Server) -> TAResult<Vec<types::instances::InstalledMod>> {
    let server_id = server
        .clone()
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;

    if !is_instance_installed(server.clone())? {
        return Ok(Vec::new());
    }

    let mods = {
        let instances = AppClient::get().local_instances.lock().unwrap();

        instances
            .get(&server_id)
            .ok_or_else(|| anyhow!("インスタンスの取得に失敗"))?
            .mods
            .clone()
    };

    Ok(mods)
}

#[tauri::command]
pub fn need_update(server: Server, version: String) -> TAResult<bool> {
    let server_id = server
        .clone()
        .id
        .ok_or_else(|| anyhow!("サーバーidが指定されていません"))?;

    if !is_instance_installed(server.clone())? {
        return Ok(true);
    }
    let base_dir = AppClient::get()
        .get_instances_path()
        .map_err(|_| anyhow!("インスタンスのディレクトリ取得に失敗しました"))?
        .join(server_id);

    if !base_dir.join("mods").is_dir() {
        return Ok(true);
    }

    let is_same_pack = fs::read_to_string(base_dir.join("pack.txt"))
        .is_ok_and(|data| data.trim() == server.pack.unwrap());
    let is_same_version =
        fs::read_to_string(base_dir.join("version.txt")).is_ok_and(|data| data.trim() == version);
    let is_jvm_exists = fs::read_to_string(base_dir.join("jvm_args.txt")).is_ok();

    Ok(!is_same_version || !is_same_pack || !is_jvm_exists)
}

#[tauri::command]
pub async fn launch_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    account_uuid: Option<String>,
    server_name: Option<String>,
    server_address: Option<String>,
) -> TAResult<()> {
    instances::launch_instance(
        app,
        instance_id,
        version,
        account_uuid,
        server_name,
        server_address,
    )
    .await?;
    Ok(())
}

#[tauri::command]
pub async fn download_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    pack: String,
    server_name: Option<String>,
    server_address: Option<String>,
) -> TAResult<()> {
    instances::download_instance(app, instance_id, version, pack, server_name, server_address)
        .await?;
    Ok(())
}
