use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;
use std::println;
use std::sync::RwLock;

use crate::app_data::{LAUNCHER_VERSION, get_appdata, get_instances_path};

pub fn default_uuid() -> String {
    "none".to_string()
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub appdata: PathBuf,
    pub version: String,
    #[serde(default = "default_uuid")]
    pub account_uuid: String,
}

static CONFIG: RwLock<Option<Config>> = RwLock::new(None);

pub fn get_path() -> Result<PathBuf, ()> {
    let appdata = get_appdata().unwrap();
    Ok(appdata.join("launcher_config.json"))
}

pub fn write_to_file(config: &Config) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(get_path().unwrap())?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, config)?;
    Ok(())
}

pub fn update_account(uuid: String) {
    let mut data = CONFIG.write().unwrap();
    data.as_mut().unwrap().account_uuid = uuid;
    let _ = write_to_file(data.as_ref().unwrap());
}

pub fn init() -> Result<(), String> {
    let mut cfg = Config {
        appdata: get_appdata().unwrap(),
        version: LAUNCHER_VERSION.to_string(),
        account_uuid: default_uuid()
    };

    //こんふぃぐがない場合
    if !fs::exists(get_path().unwrap()).unwrap_or(false) {
        let _ = write_to_file(&cfg);
        println!("Config not found creating new")
    } else {
        //ある場合
        let path = get_path().unwrap();
        let reader = BufReader::new(File::open(path).unwrap());
        match serde_json::from_reader::<_, Config>(reader) {
            Ok(mut json) => {
                if json.version != cfg.version {
                    json.version = cfg.version;
                    let _ = write_to_file(&json);
                }
                cfg = json;
            }
            Err(_) => {
                let _ = write_to_file(&cfg);
                println!("Config invalid creating new")
            }
        }
        println!("Loaded config from disk")
    }

    if !fs::exists(get_instances_path().unwrap()).unwrap_or(false) {
        let _ = fs::create_dir(get_instances_path().unwrap());
    }

    let mut data = CONFIG.write().unwrap();
    *data = Some(cfg);

    Ok(())
}

pub fn get() -> Config {
    CONFIG.read().unwrap().as_ref().unwrap().clone()
}
