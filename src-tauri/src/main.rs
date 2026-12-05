// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::println;
use zitaku_keibi_launcher_lib::app_data::get_appdata;
use zitaku_keibi_launcher_lib::instances::get_instances;
use zitaku_keibi_launcher_lib::account::ensure_portablemc_exe;

fn main() {
    let appdata = get_appdata().unwrap(); //失敗したらあなたのOSは破損しています:thumbsdown:
    if !fs::exists(&appdata).unwrap_or(false) {
        println!("AppData directory not found creating new...");
        let _ = fs::create_dir(appdata);
    }
    let _ = zitaku_keibi_launcher_lib::config::init();
    
    ensure_portablemc_exe();

    zitaku_keibi_launcher_lib::run()
}
