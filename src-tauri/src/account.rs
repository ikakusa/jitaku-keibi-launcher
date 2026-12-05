//ここだけベースはAIにださせています
use fs::File;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;
use std::{fs, println, vec};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::Mutex;
use tokio::time::{Duration, sleep};

use crate::app_data::{get_appdata, get_instances_path};
use crate::config;

use zip::ZipArchive;

fn get_pmc_base_dir() -> Result<PathBuf, String> {
    Ok(get_appdata().map(|p| p.join("portablemc")).unwrap())
}

fn build_common_args(base_dir: &Path, instance_dir: &Path) -> Vec<String> {
    let db_file = base_dir.join("portablemc_msa.json");
    vec![
        "--main-dir".to_string(),
        instance_dir.to_string_lossy().to_string(),
        "--msa-db-file".to_string(),
        db_file.to_string_lossy().to_string(),
    ]
}

fn create_pmc_command(exe_path: &Path, work_dir: &Path) -> Command {
    let mut cmd = Command::new(exe_path);
    cmd.current_dir(work_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
    cmd
}

static INSTALL_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
pub async fn ensure_portablemc_exe() -> Result<PathBuf, String> {
    let dir = get_pmc_base_dir()?;
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| e.to_string())?;

    let exe_path = dir.join("portablemc.exe");
    if exe_path.exists() {
        return Ok(exe_path);
    }

    let lock = INSTALL_LOCK.get_or_init(|| Mutex::new(()));
    let _guard = lock.lock().await;

    let client = reqwest::Client::builder()
        .user_agent("tauri-mc-launcher")
        .build()
        .map_err(|e| e.to_string())?;

    let release: serde_json::Value = client
        .get("https://api.github.com/repos/theorzr/portablemc/releases/latest")
        .send()
        .await
        .map_err(|e| format!("GitHub API通信失敗: {}", e))?
        .error_for_status()
        .map_err(|e| format!("GitHub APIエラー: {}", e))?
        .json()
        .await
        .map_err(|e| format!("JSONパース失敗: {}", e))?;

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
        .ok_or("最新リリースに Windows 用 zip が見つかりませんでした")?;

    let zip_bytes = client
        .get(&zip_url)
        .send()
        .await
        .map_err(|e| format!("ZIPダウンロード失敗: {}", e))?
        .error_for_status()
        .map_err(|e| format!("ZIPステータスエラー: {}", e))?
        .bytes()
        .await
        .map_err(|e| format!("ZIP読み取り失敗: {}", e))?;

    let extract_dir = dir.clone();
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let reader = Cursor::new(zip_bytes);
        let mut archive = ZipArchive::new(reader).map_err(|e| format!("ZIP解析失敗: {}", e))?;

        for i in 0..archive.len() {
            let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
            if file.is_dir() {
                continue;
            }

            if let Some(file_name) = file
                .enclosed_name()
                .and_then(|p| p.file_name().map(|n| n.to_os_string()))
            {
                let out_path = extract_dir.join(file_name);
                let mut buf = Vec::new();
                file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
                std::fs::write(&out_path, &buf).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())??;

    if !exe_path.exists() {
        return Err("ZIP内に portablemc.exe が見つかりませんでした".to_string());
    }

    sleep(Duration::from_millis(150)).await;

    Ok(exe_path)
}

#[derive(Clone, serde::Serialize)]
struct DeviceCodePayload {
    verification_uri: String,
    user_code: String,
}

#[derive(Clone, serde::Serialize)]
struct FinishLoginPayload {}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct AccountInfo {
    pub uuid: String,
    pub username: String,
    pub is_valid: bool,
}

#[tauri::command]
pub async fn add_microsoft_account(app: AppHandle) -> Result<AccountInfo, String> {
    let exe_path = ensure_portablemc_exe().await?;
    let base_dir = get_pmc_base_dir()?;

    let mut args = vec!["--output".to_string(), "machine".to_string()];
    args.extend([
        "auth".to_string(),
        "login".to_string(),
        "--no-browser".to_string(),
    ]);
    args.extend(build_common_args(&base_dir, &base_dir));

    let mut child = create_pmc_command(&exe_path, &base_dir)
        .args(&args)
        .spawn()
        .map_err(|e| format!("portablemc起動失敗: {}", e))?;

    let stdout = child.stdout.take().ok_or("stdout取得失敗")?;
    let mut reader = BufReader::new(stdout).lines();

    let mut logged_in_account: Option<AccountInfo> = None;

    while let Some(line) = reader.next_line().await.map_err(|e| e.to_string())? {
        println!("[portablemc login] {}", line);

        let cols: Vec<&str> = line.split('\t').collect();

        if let Some(uri) = cols.iter().find(|c| c.starts_with("https://")) {
            let code = cols
                .iter()
                .skip(1)
                .find(|c| !c.starts_with("http") && c.len() >= 6 && c.len() <= 16)
                .unwrap_or(&"");

            app.emit(
                "msa-device-code",
                DeviceCodePayload {
                    verification_uri: uri.to_string(),
                    user_code: code.to_string(),
                },
            )
            .map_err(|e| e.to_string())?;
        }

        if cols.len() >= 3 && (cols[1].len() == 32 || cols[1].len() == 36) {
            logged_in_account = Some(AccountInfo {
                uuid: cols[1].to_string(),
                username: cols[2].to_string(),
                is_valid: true,
            });
        }
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("ログイン失敗 (exit code: {:?})", status.code()));
    }

    app.emit("msa-login-finish", FinishLoginPayload {})
        .map_err(|e| e.to_string())?;

    if let Some(acc) = logged_in_account {
        Ok(acc)
    } else {
        let accounts = list_accounts().await?;
        accounts
            .into_iter()
            .last()
            .ok_or_else(|| "ログイン後のアカウント情報取得に失敗しました".to_string())
    }
}

#[tauri::command]
pub async fn list_accounts() -> Result<Vec<AccountInfo>, String> {
    let exe_path = ensure_portablemc_exe().await?;
    let base_dir = get_pmc_base_dir()?;
    let db_file = base_dir.join("portablemc_msa.json");

    if !db_file.exists() {
        return Ok(vec![]);
    }

    let mut args = vec![
        "--main-dir".to_string(),
        base_dir.to_str().unwrap().to_string(),
    ];
    args.extend(["--output".to_string(), "machine".to_string()]);
    args.extend(["auth".to_string(), "list".to_string()]);
    args.extend(build_common_args(&base_dir, &base_dir));

    let output = create_pmc_command(&exe_path, &base_dir)
        .args(&args)
        .output()
        .await
        .map_err(|e| format!("auth list 実行失敗: {}", e))?;

    if !output.status.success() {
        return Err("アカウント一覧の取得に失敗しました".to_string());
    }

    let stdout_str = String::from_utf8_lossy(&output.stdout);
    let mut accounts = Vec::new();

    for line in stdout_str.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() >= 3 && (cols[2].len() == 32 || cols[2].len() == 36) {
            accounts.push(AccountInfo {
                uuid: cols[2].to_string(),
                username: cols[1].to_string(),
                is_valid: true,
            });
        }
    }

    Ok(accounts)
}

#[tauri::command]
pub async fn get_active_account() -> Result<Option<AccountInfo>, String> {
    let accounts = list_accounts().await?;
    let config = config::get();
    let config_account_uuid = config.account_uuid;
    let mut acc = accounts
        .clone()
        .into_iter()
        .find(|a| a.is_valid)
        .ok_or("アカウントの取得に失敗")?;
    match accounts
        .into_iter()
        .find(|a| a.is_valid && a.uuid == config_account_uuid)
    {
        Some(info) => {
            acc = info;
        }
        None => {}
    }
    config::update_account(acc.uuid.clone());
    Ok(Some(acc))
}

#[tauri::command]
pub async fn download_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    pack: String,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<(), String> {
    run_portablemc_start(
        app,
        instance_id,
        version,
        None,
        true,
        Some(pack),
        server_name,
        server_address,
    )
    .await
}

#[tauri::command]
pub async fn launch_instance(
    app: AppHandle,
    instance_id: String,
    version: String,
    account_uuid: Option<String>,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<(), String> {
    run_portablemc_start(
        app,
        instance_id,
        version,
        account_uuid,
        false,
        None,
        server_name,
        server_address,
    )
    .await
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartDownloadPayload {
    server_id: String,
    version: String,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestModLoader {}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestMod {
    pub name: String,
    pub description: String,
    pub side: String,
    pub version: String,
    pub filename: String,
    pub url: String,
    pub sha256: String,
    pub project_url: String,
    pub required: Option<bool>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestServer {
    pub id: String,
    pub r#type: String,
    pub version: String,
    pub pack_version: String,
    #[serde(rename = "mod-loader")]
    pub mod_loader: ManifestModLoader,
    pub mods: Vec<ManifestMod>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Default)]
struct ServersDat {
    servers: Vec<ServerEntry>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct ServerEntry {
    name: String,
    ip: String,
    hidden: i32,
}

/// ダウンロードと起動の共通処理 dry_run = だうんろーど
async fn run_portablemc_start(
    app: AppHandle,
    instance_id: String,
    version: String,
    account_uuid: Option<String>,
    dry_run: bool,
    pack_date: Option<String>,
    server_name: Option<String>,
    server_address: Option<String>,
) -> Result<(), String> {
    let exe_path = ensure_portablemc_exe().await?;
    let exe_dir = get_pmc_base_dir()?;
    let base_dir = get_instances_path()?;

    let mc_dir = base_dir.join(&instance_id);
    tokio::fs::create_dir_all(&mc_dir)
        .await
        .map_err(|e| e.to_string())?;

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
        .map_err(|e| format!("portablemc start 起動失敗: {}", e))?;

    let stdout = child.stdout.take().ok_or("stdout取得失敗")?;
    let mut reader = BufReader::new(stdout).lines();

    while let Some(line) = reader.next_line().await.map_err(|e| e.to_string())? {
        let _ = app.emit("pmc-progress", &line);
    }

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!(
            "インスタンス処理失敗 (exit code: {:?})",
            status.code()
        ));
    }

    //pack.txtで最終更新日を示す
    if let Some(pack) = pack_date {
        fs::write(mc_dir.join("pack.txt"), pack).map_err(|e| e.to_string())?;
    }
    fs::write(mc_dir.join("version.txt"), version).map_err(|e| e.to_string())?;

    if !fs::exists(mc_dir.join("mods")).unwrap_or(false) {
        fs::create_dir(mc_dir.join("mods")).map_err(|e| e.to_string())?;
    }
    //

    //modちぇっく
    if let Ok(json) = reqwest::get("https://zitaku-keibi.com/api/manifest")
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<ManifestServer>>()
        .await
    {
        if let Some(server) = json.iter().find(|s| s.r#type == instance_id) {
            let mods_dir = mc_dir.join("mods");
            let _ = std::fs::create_dir_all(&mods_dir);

            for m in &server.mods {
                if fs::exists(mods_dir.join(&m.filename)).unwrap_or(false) {
                    continue;
                }
                if let Ok(res) = reqwest::get(&m.url).await {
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
        let mut data: ServersDat = if servers_path.exists() {
            let bytes = fs::read(&servers_path).map_err(|e| e.to_string())?;
            fastnbt::from_bytes(&bytes).map_err(|e| e.to_string())?
        } else {
            ServersDat::default()
        };

        if data
            .servers
            .iter()
            .find(|s| s.name == name && s.ip == server_addr)
            .is_none()
        {
            data.servers.push(ServerEntry {
                name: name,
                ip: server_addr,
                hidden: 0,
            });
        }

        let out_bytes = fastnbt::to_bytes(&data).map_err(|e| e.to_string())?;
        if let Some(parent) = servers_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&servers_path, out_bytes).map_err(|e| e.to_string())?;
    }
    //

    let _ = app.emit("pmc-download-finish", "download finish");

    Ok(())
}
