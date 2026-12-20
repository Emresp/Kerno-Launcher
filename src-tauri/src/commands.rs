//! Frontend'e açılan Tauri IPC komutları (PLAN.md Bölüm 4 sözleşmesi).

use tauri::{AppHandle, Emitter};

use crate::core::{config, launcher};
use crate::infra::mojang;
use crate::models::{Config, VersionSummary};

#[tauri::command]
pub fn load_config() -> Config {
    config::load_config()
}

#[tauri::command]
pub fn save_config(config: Config) -> Result<(), String> {
    config::save_config(&config).map_err(String::from)
}

#[tauri::command]
pub async fn fetch_versions() -> Result<Vec<VersionSummary>, String> {
    mojang::fetch_release_versions().await.map_err(String::from)
}

#[tauri::command]
pub async fn install_version(app: AppHandle, version_id: String) -> Result<(), String> {
    launcher::install_version(&version_id, move |progress| {
        let _ = app.emit("download-progress", &progress);
    })
    .await
    .map_err(String::from)
}
