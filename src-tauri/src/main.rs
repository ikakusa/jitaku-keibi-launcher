// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::println;
use zitaku_keibi_launcher_lib::app_client::{self, AppClient};
use zitaku_keibi_launcher_lib::config;
use zitaku_keibi_launcher_lib::utils::engine_util;

fn main() {
    let appdata = app_client::get_appdata().unwrap(); //失敗したらあなたのOSは破損しています:thumbsdown:
    if !fs::exists(&appdata).unwrap_or(false) {
        println!("AppDataにディレクトリーがないので作成します");
        let _ = fs::create_dir(appdata);
    }

    let instance_path = AppClient::get().get_instances_path().unwrap();
    if instance_path != config::default_instances_path()
        && let Ok(read_dir) = fs::read_dir(config::default_instances_path())
    {
        for entry in read_dir.flatten() {
            let _ = fs::rename(entry.path(), instance_path.join(entry.file_name()));
        }
    }

    let _ = engine_util::ensure_portablemc_exe();

    zitaku_keibi_launcher_lib::run()
}
