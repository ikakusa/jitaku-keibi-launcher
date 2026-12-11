pub mod account;
pub mod app_client;
pub mod config;
pub mod engine;
pub mod instances;
pub mod server;

#[path = "./commands/commands.rs"]
pub mod commands;

#[path = "./types/types.rs"]
pub mod types;

#[path = "./utils/utils.rs"]
pub mod utils;

use crate::app_client::AppClient;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|_| {
            //インストール済みインスタンスの更新
            tauri::async_runtime::spawn(AppClient::monitor_instance_loop());
            Ok(())
        })
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::config_command::get_appdata_path,
            commands::config_command::get_config,
            commands::config_command::set_config,
            commands::config_command::set_instance_path,
            commands::instance_command::get_active_servers,
            commands::instance_command::is_instance_installed,
            commands::account_command::add_microsoft_account,
            commands::account_command::list_accounts,
            commands::account_command::get_active_account,
            commands::instance_command::launch_instance,
            commands::instance_command::download_instance,
            commands::instance_command::get_pack_date,
            commands::instance_command::need_update,
            commands::instance_command::get_installed_mods,
            commands::instance_command::get_total_mods
        ])
        .run(tauri::generate_context!())
        .expect("田売り失敗");
}
