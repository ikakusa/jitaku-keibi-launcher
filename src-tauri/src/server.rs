use crate::AppClient;
use crate::types::instances;
use anyhow::Result;

pub async fn get_active_servers() -> Result<instances::ServersResponse> {
    let url = "https://zitaku-keibi.com/api/overview";
    let servers: instances::ServersResponse =
        AppClient::get().http.get(url).send().await?.json().await?;
    Ok(servers)
}
