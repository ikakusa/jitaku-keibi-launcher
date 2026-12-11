use crate::app_client::{AppClient, DEFAULT_JVM};
use crate::instances;
use crate::types::{manifest, server};
use crate::utils::engine_util::{
    build_common_args, create_pmc_command, ensure_portablemc_exe, get_pmc_base_dir,
};
use anyhow::{Result, anyhow};
use std::fs::File;
use std::io::Write;
use tauri::{AppHandle, Emitter};
use tokio::fs;
use tokio::io::{AsyncBufReadExt, BufReader};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadPayload {
    server_id: String,
    version: String,
}

/// ダウンロードと起動の共通処理 dry_run = だうんろーど
pub async fn run_portablemc_start(
    app: AppHandle,
    instance_id: String,
    version: String,
    account_uuid: Option<String>,
    dry_run: bool,
    pack_date: Option<String>,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<()> {
    let exe_path = ensure_portablemc_exe().await?;
    let exe_dir = get_pmc_base_dir()?;
    let base_dir = AppClient::get().get_instances_path()?;

    let mc_dir = base_dir.join(&instance_id);
    tokio::fs::create_dir_all(&mc_dir)
        .await
        .map_err(|e| anyhow!(e))?;

    let mut args = vec!["--output".to_string(), "machine".to_string()];
    args.push("start".to_string());
    args.extend(build_common_args(&exe_dir, &mc_dir));

    if dry_run {
        args.push("--dry".to_string());
    }

    if let Some(uuid) = account_uuid {
        args.push("-a".to_string());
        args.push("-i".to_string());
        args.push(uuid);
    }

    let jvm_arg = instances::get_jvm(instance_id.clone())
        .unwrap()
        .split(" ")
        .map(String::from)
        .collect::<Vec<String>>()
        .join(",");
    args.push(format!("--jvm-arg={}", jvm_arg));

    args.push(version.clone());

    if dry_run {
        let _ = app.emit(
            "pmc-message",
            StartDownloadPayload {
                server_id: instance_id.clone(),
                version: version.clone(),
            },
        );
    }

    let mut child = create_pmc_command(&exe_path, &base_dir)
        .args(&args)
        .spawn()
        .map_err(|e| anyhow!("portablemc start 起動失敗: {}", e))?;

    let stdout = child.stdout.take().ok_or(anyhow!("stdout取得失敗"))?;
    let mut reader = BufReader::new(stdout).lines();

    while let Some(line) = reader.next_line().await.map_err(|e| anyhow!(e))? {
        let _ = app.emit("pmc-progress", &line);
    }

    let status = child.wait().await.map_err(|e| anyhow!(e))?;
    if !status.success() {
        return Err(anyhow!(
            "インスタンス処理失敗 (exit code: {:?})",
            status.code()
        ));
    }

    //pack.txtで最終更新日を示す
    if let Some(pack) = pack_date {
        fs::write(mc_dir.join("pack.txt"), pack)
            .await
            .map_err(|e| anyhow!(e))?;
    }
    fs::write(mc_dir.join("version.txt"), version)
        .await
        .map_err(|e| anyhow!(e))?;

    fs::write(mc_dir.join("jvm_args.txt"), DEFAULT_JVM.to_string())
        .await
        .map_err(|e| anyhow!(e))?;

    if !std::fs::exists(mc_dir.join("mods")).unwrap_or(false) {
        fs::create_dir(mc_dir.join("mods"))
            .await
            .map_err(|e| anyhow!(e))?;
    }
    //

    //modちぇっく
    if let Ok(json) = AppClient::get()
        .http
        .get("https://zitaku-keibi.com/api/manifest")
        .send()
        .await
        .map_err(|e| anyhow!(e))?
        .json::<Vec<manifest::ManifestServer>>()
        .await
    {
        if let Some(server) = json.iter().find(|s| s.r#type == instance_id) {
            let mods_dir = mc_dir.join("mods");
            let _ = std::fs::create_dir_all(&mods_dir);

            for m in &server.mods {
                if std::fs::exists(mods_dir.join(&m.filename)).unwrap_or(false) {
                    continue;
                }
                if let Ok(res) = AppClient::get().http.get(&m.url).send().await {
                    if let Ok(bytes) = res.bytes().await {
                        if let Ok(mut out) = File::create(mods_dir.join(&m.filename)) {
                            let _ = app.emit("pmc-progress", format!("Downloading {}", m.filename));
                            let _ = out.write_all(&bytes);
                        }
                    }
                }
            }
        }
    }
    //

    //servers.data
    if let Some(server_addr) = server_address
        && let Some(name) = server_name
    {
        let servers_path = mc_dir.join("servers.dat");
        let mut data: server::ServersDat = if servers_path.exists() {
            let bytes = tokio::fs::read(&servers_path)
                .await
                .map_err(|e| anyhow!(e))?;
            fastnbt::from_bytes(&bytes).map_err(|e| anyhow!(e))?
        } else {
            server::ServersDat::default()
        };

        if data
            .servers
            .iter()
            .find(|s| s.name == name && s.ip == server_addr)
            .is_none()
        {
            data.servers.push(server::ServerEntry {
                name: name,
                ip: server_addr,
                hidden: 0,
            });
        }

        let out_bytes = fastnbt::to_bytes(&data).map_err(|e| anyhow!(e))?;
        if let Some(parent) = servers_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| anyhow!(e))?;
        }
        tokio::fs::write(&servers_path, out_bytes)
            .await
            .map_err(|e| anyhow!(e))?;
    }
    //

    let _ = app.emit("pmc-download-finish", "download finish");

    Ok(())
}
