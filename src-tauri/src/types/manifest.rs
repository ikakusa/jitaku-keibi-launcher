use serde;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestModLoader {}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestMod {
    pub name: String,
    pub description: String,
    pub side: String,
    pub version: String,
    pub filename: String,
    pub url: String,
    pub sha256: String,
    pub project_url: String,
    pub required: Option<bool>,
}

#[derive(Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestServer {
    pub id: String,
    pub r#type: String,
    pub version: String,
    pub pack_version: String,
    #[serde(rename = "mod-loader")]
    pub mod_loader: ManifestModLoader,
    pub mods: Vec<ManifestMod>,
}
