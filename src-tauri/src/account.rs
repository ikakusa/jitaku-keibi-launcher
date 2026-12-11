//ここだけベースはAIにださせています
use crate::app_client::AppClient;
use crate::utils::engine_util::{
    build_common_args, create_pmc_command, ensure_portablemc_exe, get_pmc_base_dir,
};
use anyhow::{Result, anyhow};
use std::{println, vec};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};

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

//tauri command
pub async fn add_microsoft_account(app: AppHandle) -> Result<AccountInfo> {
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
        .map_err(|e| anyhow!("portablemc起動失敗: {}", e))?;

    let stdout = child.stdout.take().ok_or(anyhow!("stdout取得失敗"))?;
    let mut reader = BufReader::new(stdout).lines();

    let mut logged_in_account: Option<AccountInfo> = None;

    while let Some(line) = reader.next_line().await.map_err(|e| anyhow!(e))? {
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
            .map_err(|e| anyhow!(e))?;
        }

        if cols.len() >= 3 && (cols[1].len() == 32 || cols[1].len() == 36) {
            logged_in_account = Some(AccountInfo {
                uuid: cols[1].to_string(),
                username: cols[2].to_string(),
                is_valid: true,
            });
        }
    }

    let status = child.wait().await.map_err(|e| anyhow!(e))?;
    if !status.success() {
        return Err(anyhow!("ログイン失敗 (exit code: {:?})", status.code()));
    }

    app.emit("msa-login-finish", FinishLoginPayload {})
        .map_err(|e| anyhow!(e))?;

    if let Some(acc) = logged_in_account {
        Ok(acc)
    } else {
        let accounts = list_accounts().await?;
        accounts
            .into_iter()
            .last()
            .ok_or_else(|| anyhow!("ログイン後のアカウント情報取得に失敗しました"))
    }
}

pub async fn list_accounts() -> Result<Vec<AccountInfo>> {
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
        .map_err(|e| anyhow!("auth list 実行失敗: {}", e))?;

    if !output.status.success() {
        return Err(anyhow!("アカウント一覧の取得に失敗しました"));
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

pub async fn get_active_account() -> Result<Option<AccountInfo>> {
    let accounts = list_accounts().await?;
    let config_account_uuid = {
        let config = AppClient::get()
            .config
            .lock()
            .map_err(|_| anyhow!("config lock失敗"))?;
        config.account_uuid.clone()
    };

    let mut acc = accounts
        .iter()
        .find(|a| a.is_valid && a.uuid == config_account_uuid)
        .or_else(|| accounts.iter().find(|a| a.is_valid))
        .cloned()
        .ok_or_else(|| anyhow!("アカウントの取得に失敗"))?;

    match accounts
        .into_iter()
        .find(|a| a.is_valid && a.uuid == config_account_uuid)
    {
        Some(info) => {
            acc = info;
        }
        None => {}
    }

    if acc.uuid != config_account_uuid {
        let mut cfg = AppClient::get()
            .config
            .lock()
            .map_err(|e| anyhow!("Configのロックに失敗しました: {}", e))?;
        cfg.update_account(acc.uuid.clone());
    }
    Ok(Some(acc))
}
