use anyhow::{Result, anyhow};
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use crate::config::{self, Config};

pub static LAUNCHER_VERSION: &str = "1.0.5";
pub static APP_NAME: &str = "com.ikasa.zitaku-keibi-launcher";
pub static DEFAULT_JVM: &str = "-Xmx8G -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M";

pub struct AppClient {
    pub config: Mutex<config::Config>,
    pub http: reqwest::Client,
}

pub fn get_appdata() -> Result<PathBuf> {
    if let Some(mut path) = dirs::data_dir() {
        path.push(APP_NAME);
        return Ok(path);
    }
    Err(anyhow!("パスが見つかりません"))
}

impl AppClient {
    pub fn get() -> &'static AppClient {
        CLIENT.get_or_init(|| AppClient {
            config: Mutex::new(Config::init()),
            http: reqwest::Client::builder()
                .user_agent("tauri-mc-launcher")
                .build()
                .unwrap(),
        })
    }

    pub fn get_instances_path(&self) -> Result<PathBuf> {
        let path = self.config.lock().unwrap().instances_path.clone();
        Ok(path)
    }
}

static CLIENT: OnceLock<AppClient> = OnceLock::new();
