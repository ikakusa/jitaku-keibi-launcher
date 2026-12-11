use crate::app_client::{AppClient, DEFAULT_JVM};
use crate::engine;
use crate::types::{self};
use anyhow::{Result, anyhow};
use std::fs;
use std::path::PathBuf;
use tauri::AppHandle;

pub async fn download_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    pack: String,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<()> {
    engine::run_portablemc_start(
        app,
        instance_id,
        version,
        None,
        true,
        Some(pack),
        server_name,
        server_address,
    )
    .await?;
    Ok(())
}

pub async fn launch_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    account_uuid: Option<String>,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<()> {
    engine::run_portablemc_start(
        app,
        instance_id,
        version,
        account_uuid,
        false,
        None,
        server_name,
        server_address,
    )
    .await?;
    Ok(())
}

pub fn is_instance(path: PathBuf) -> Result<bool> {
    let pack_exist = path.join("pack.txt").is_file()
        && fs::read_to_string(path.join("pack.txt")).is_ok_and(|txt| !txt.is_empty());

    let version_exist = path.join("version.txt").is_file()
        && fs::read_to_string(path.join("version.txt")).is_ok_and(|txt| !txt.is_empty());

    let mod_exist = path.join("mods").is_dir();
    Ok(pack_exist && version_exist && mod_exist)
}

pub fn get_installed_mods(id: String) -> Result<Vec<types::instances::InstalledMod>> {
    let mods_dir = get_instance_path(id.clone())?.join("mods");
    if !mods_dir.exists() {
        return Ok(Vec::new());
    }

    let names = fs::read_dir(mods_dir)
        .map_err(|e| anyhow!(e))?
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
            types::instances::InstalledMod { path, name }
        })
        .collect();
    Ok(names)
}

pub fn get_instance_path(id: String) -> Result<PathBuf> {
    let base_dir = AppClient::get()
        .get_instances_path()
        .map_err(|_| anyhow!("インスタンスのディレクトリ取得に失敗しました"))?
        .join(id);
    Ok(base_dir)
}

pub fn get_version(id: String) -> Result<String> {
    let path = get_instance_path(id)?;
    if is_instance(path.clone()).is_err() {
        return Err(anyhow!("インスタンスではありません"));
    }

    let data = fs::read_to_string(path.join("version.txt"))?;
    Ok(data)
}

pub fn get_pack_date(id: String) -> Result<String> {
    let path = get_instance_path(id)?;
    if is_instance(path.clone()).is_err() {
        return Err(anyhow!("インスタンスではありません"));
    }

    let data = fs::read_to_string(path.join("pack.txt"))?;
    Ok(data)
}

pub fn get_jvm(id: String) -> Result<String> {
    let path = get_instance_path(id)?;
    if is_instance(path.clone()).is_err() {
        return Err(anyhow!("インスタンスではありません"));
    }

    let data = fs::read_to_string(path.join("jvm_args.txt")).unwrap_or(DEFAULT_JVM.to_string());
    Ok(data)
}
