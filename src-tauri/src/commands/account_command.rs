use crate::account::{self, AccountInfo};

use anyhow_tauri::TAResult;
use tauri::AppHandle;

#[tauri::command]
pub async fn add_microsoft_account(app: AppHandle) -> TAResult<AccountInfo> {
    let res = account::add_microsoft_account(app).await?;
    Ok(res)
}

#[tauri::command]
pub async fn list_accounts() -> TAResult<Vec<AccountInfo>> {
    let res = account::list_accounts().await?;
    Ok(res)
}

#[tauri::command]
pub async fn get_active_account() -> TAResult<Option<AccountInfo>> {
    let res = account::get_active_account().await?;
    Ok(res)
}
