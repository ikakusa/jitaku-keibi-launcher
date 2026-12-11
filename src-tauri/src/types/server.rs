use serde;

#[derive(serde::Serialize, serde::Deserialize, Debug, Default)]
pub struct ServersDat {
    pub servers: Vec<ServerEntry>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct ServerEntry {
    pub name: String,
    pub ip: String,
    pub hidden: i32,
}
