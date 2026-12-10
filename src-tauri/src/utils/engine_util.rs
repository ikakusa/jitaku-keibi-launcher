use anyhow::{anyhow, Result};
use std::{io::{Cursor, Read}};
use crate::app_client::{self, AppClient};
use std::sync::{OnceLock};
use tokio::{
    sync::Mutex
};
use std::path::{Path, PathBuf};
use zip::ZipArchive;
use std::process::Stdio;
use tokio::process::Command;

pub fn get_pmc_base_dir() -> Result<PathBuf> {
    Ok(app_client::get_appdata()
        .map(|p| p.join("portablemc"))
        .unwrap())
}

static INSTALL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
pub async fn ensure_portablemc_exe() -> Result<PathBuf> {
    let dir = get_pmc_base_dir()?;
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| anyhow!(e))?;

    let exe_path = dir.join("portablemc.exe");
    if exe_path.exists() {
        return Ok(exe_path);
    }

    let lock = INSTALL_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().await;

    let client = &AppClient::get().http;

    let release: serde_json::Value = client
        .get("https://api.github.com/repos/theorzr/portablemc/releases/latest")
        .send()
        .await
        .map_err(|e| anyhow!("GitHub API通信失敗: {}", e))?
        .error_for_status()
        .map_err(|e| anyhow!("GitHub APIエラー: {}", e))?
        .json()
        .await
        .map_err(|e| anyhow!("JSONパース失敗: {}", e))?;

    let zip_url = release["assets"]
        .as_array()
        .and_then(|assets| {
            assets.iter().find_map(|asset| {
                let name = asset["name"].as_str()?;
                if name.ends_with(".zip")
                    && (name.contains("x86_64") || name.contains("64"))
                    && (name.contains("windows") || name.contains("msvc"))
                {
                    asset["browser_download_url"].as_str().map(String::from)
                } else {
                    None
                }
            })
        })
        .ok_or(anyhow!(
            "最新リリースに Windows 用 zip が見つかりませんでした"
        ))?;

    let zip_bytes = client
        .get(&zip_url)
        .send()
        .await
        .map_err(|e| anyhow!("ZIPダウンロード失敗: {}", e))?
        .error_for_status()
        .map_err(|e| anyhow!("ZIPステータスエラー: {}", e))?
        .bytes()
        .await
        .map_err(|e| anyhow!("ZIP読み取り失敗: {}", e))?;

    let extract_dir = dir.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<()> {
        let reader = Cursor::new(zip_bytes);
        let mut archive = ZipArchive::new(reader).map_err(|e| anyhow!("ZIP解析失敗: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| anyhow!(e))?;
            if file.is_dir() {
                continue;
            }

            if let Some(file_name) = file
                .enclosed_name()
                .and_then(|p| p.file_name().map(|n| n.to_os_string()))
            {
                let out_path = extract_dir.join(file_name);
                let mut buf = Vec::new();
                file.read_to_end(&mut buf).map_err(|e| anyhow!(e))?;
                std::fs::write(&out_path, &buf).map_err(|e| anyhow!(e))?;
            }
        }
        Ok(())
    })
    .await?
    .map_err(|e| anyhow!(e))?;

    if !exe_path.exists() {
        return Err(anyhow!("ZIP内に portablemc.exe が見つかりませんでした"));
    }

    tokio::time::sleep(tokio::time::Duration::from_millis(150)).await;

    Ok(exe_path)
}

pub fn build_common_args(base_dir: &Path, instance_dir: &Path) -> Vec<String> {
    let db_file = base_dir.join("portablemc_msa.json");
    return vec![
        "--main-dir".to_string(),
        instance_dir.to_string_lossy().to_string(),
        "--msa-db-file".to_string(),
        db_file.to_string_lossy().to_string()
    ];
}

pub fn create_pmc_command(exe_path: &Path, work_dir: &Path) -> Command {
    let mut cmd = Command::new(exe_path);
    cmd.current_dir(work_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd
}