use std::{path::PathBuf, println};
use serde::{Deserialize, Serialize};
use reqwest;
use std::vec::Vec;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Mod {
    pub name: String,
    pub version: String,
    pub side: String,
    pub description: String,
    pub required: bool,
    pub link: String,
    pub url: String,
    pub game: String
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
    pub version: Option<String>
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Servers {
    pub name: Option<String>,
    pub games: Option<Vec<Server>>,
    pub status: Option<String>
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ServersResponse {
    pub server: Option<Servers>
}

pub struct Instance {
    pub server_id: String,
    pub version: String,
    pub game: String,
    pub dir: PathBuf,
    pub jbm_args: String
}

pub async fn get_active_servers() -> Result<ServersResponse, reqwest::Error> {
    let url = "https://zitaku-keibi.com/api/overview";
    let servers: ServersResponse = reqwest::get(url).await?.json().await?;
    Ok(servers)
}

pub async fn get_instances() -> ServersResponse {
    get_active_servers().await.unwrap()
}