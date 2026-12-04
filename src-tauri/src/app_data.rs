use std::path::PathBuf;

pub static LAUNCHER_VERSION: &str = "1.0.1";

pub fn get_appdata() -> Option<PathBuf> {
    if let Some(mut path) = dirs::data_dir() {
        path.push("com.ikasa.zitaku-keibi-launcher");
        return Some(path);
    }
    None
}
