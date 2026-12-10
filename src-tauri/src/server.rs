use anyhow::{Result};
use crate::types::instances;
use crate::AppClient;

// pub struct Instance {
//     pub server_id: String,
//     pub version: String,
//     pub game: String,
//     pub dir: PathBuf,
//     pub jvm_args: String
// }

pub async fn get_active_servers() -> Result<instances::ServersResponse> {
    let url = "https://zitaku-keibi.com/api/overview";
    let servers: instances::ServersResponse = AppClient::get().http.get(url).send().await?.json().await?;
    Ok(servers)
}