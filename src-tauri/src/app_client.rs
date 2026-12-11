use anyhow::{Result, anyhow};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use crate::config::{self, Config};
use crate::instances;
use crate::types::{self};

pub static LAUNCHER_VERSION: &str = "1.0.7";
pub static APP_NAME: &str = "com.ikasa.zitaku-keibi-launcher";
pub static DEFAULT_JVM: &str = "-Xmx8G -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M";

pub struct AppClient {
    pub config: Mutex<config::Config>,
    pub http: reqwest::Client,
    pub local_instances: Mutex<HashMap<String, types::instances::Instance>>,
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
            local_instances: Mutex::new(HashMap::new()),
        })
    }

    pub fn get_instances_path(&self) -> Result<PathBuf> {
        let path = self.config.lock().unwrap().instances_path.clone();
        Ok(path)
    }

    pub async fn monitor_instance_loop() {
        loop {
            let client = Self::get();
            let instances_path: PathBuf = {
                let c = client.config.lock().unwrap();
                c.instances_path.clone()
            };

            if let Ok(read_dir) = instances_path.read_dir() {
                for dir in read_dir.flatten() {
                    let dir_name = dir.file_name().to_string_lossy().to_string();
                    if !dir.file_type().is_ok_and(|f| f.is_dir()) {
                        continue;
                    }

                    if !instances::is_instance(dir.path()).is_ok_and(|f| f) {
                        continue;
                    }

                    client.local_instances.lock().unwrap().insert(
                        dir_name.clone(),
                        types::instances::Instance {
                            server_id: dir_name.clone(),
                            version: instances::get_version(dir_name.clone()).unwrap(),
                            path: dir.path(),
                            jvm_args: instances::get_jvm(dir_name.clone())
                                .unwrap_or(DEFAULT_JVM.to_string()),
                            mods: instances::get_installed_mods(dir_name).unwrap(),
                        },
                    );
                }
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        }
    }
}

static CLIENT: OnceLock<AppClient> = OnceLock::new();
