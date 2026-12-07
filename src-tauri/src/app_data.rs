use std::{fs, path::PathBuf};

use crate::config;

pub static LAUNCHER_VERSION: &str = "1.0.5";

pub fn get_appdata() -> Result<PathBuf, String> {
    if let Some(mut path) = dirs::data_dir() {
        path.push("com.ikasa.zitaku-keibi-launcher");
        return Ok(path);
    }
    Err("パスが見つかりません".to_string())
}

pub fn get_instances_path() -> Result<PathBuf, String> {
    if !fs::exists(config::get().instances_path).unwrap_or(false) {
        config::init()?;
    }
    return Ok(config::get().instances_path);
}