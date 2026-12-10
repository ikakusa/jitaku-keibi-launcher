use crate::app_client::{self, LAUNCHER_VERSION};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{File};
use std::io::{BufReader, Write};
use std::path::PathBuf;
use std::println;
use tempfile::NamedTempFile;

pub fn default_uuid() -> String {
    "none".to_string()
}

pub fn default_instances_path() -> PathBuf {
    app_client::get_appdata()
        .map(|p| p.join("instances"))
        .unwrap_or_else(|_| PathBuf::from("instances"))
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub appdata: PathBuf,
    pub version: String,
    #[serde(default = "default_uuid")]
    pub account_uuid: String,
    #[serde(default = "default_instances_path")]
    pub instances_path: PathBuf,
}

impl Config {
    pub fn get_path() -> Result<PathBuf> {
        let appdata = app_client::get_appdata().unwrap();
        Ok(appdata.join("launcher_config.json"))
    }

    pub fn write_to_file(&self) -> Result<()> {
        let file = Self::get_path().unwrap();
        let parent = file
            .parent()
            .context("なぜかconfigの親フォルダの取得に失敗")?;
        let mut tmp = NamedTempFile::new_in(parent)?;
        let json = serde_json::to_string_pretty(self)?;
        tmp.write_all(json.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(file)?;
        Ok(())
    }

    pub fn update_account(&mut self, uuid: String) {
        self.account_uuid = uuid;
        let _ = self.write_to_file();
    }

    pub fn init() -> Self {
        let default_config = Config {
            appdata: app_client::get_appdata().unwrap(),
            version: LAUNCHER_VERSION.to_string(),
            account_uuid: default_uuid(),
            instances_path: default_instances_path(),
        };

        let loaded_cfg = Self::get_path()
            .ok()
            .and_then(|path| File::open(path).ok())
            .and_then(|file| serde_json::from_reader::<_, Config>(BufReader::new(file)).ok());

        let Some(mut cfg) = loaded_cfg else {
            println!("Config not found or invalid, creating new");
            let _ = default_config.write_to_file();
            return default_config;
        };

        let mut need_save = false;
        println!("Loaded config from disk");

        if cfg.version != LAUNCHER_VERSION {
            cfg.version = LAUNCHER_VERSION.to_string();
            need_save = true;
        }

        if !cfg.instances_path.exists() {
            cfg.instances_path = default_config.instances_path;
            need_save = true;
        }

        if need_save {
            let _ = cfg.write_to_file();
        }

        cfg
    }
}
