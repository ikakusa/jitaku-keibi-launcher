use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Mod {
    pub name: String,
    pub version: String,
    pub side: String,
    pub description: String,
    pub required: bool,
    pub link: String,
    pub url: String,
    pub game: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Server {
    pub address: Option<String>,
    pub capacity: Option<i32>,
    pub game: Option<String>,
    pub id: Option<String>,
    pub loader: Option<String>,
    pub maintenance: Option<String>,
    pub mods: Option<Vec<Mod>>,
    pub notice: Option<String>,
    pub pack: Option<String>,
    pub players: Option<i32>,
    pub status: Option<String>,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Servers {
    pub name: Option<String>,
    pub games: Option<Vec<Server>>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ServersResponse {
    pub server: Option<Servers>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub path: PathBuf,
    pub name: String,
}

pub struct Instance {
    pub server_id: String,
    pub version: String,
    pub path: PathBuf,
    pub jvm_args: String,
    pub mods: Vec<InstalledMod>,
}
