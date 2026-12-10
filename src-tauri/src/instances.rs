use tauri::AppHandle;
use crate::engine;
use anyhow::{Result};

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