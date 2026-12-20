//! Frontend'e açılan Tauri IPC komutları (PLAN.md Bölüm 4 sözleşmesi).

use tauri::{AppHandle, Emitter};

use crate::core::{config, launcher};
use crate::infra::{java, mojang};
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
pub async fn check_java(required_major: u32) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || java::check_java_path(required_major))
        .await
        .map_err(|e| format!("Java kontrolü başarısız oldu: {e}"))
}

#[tauri::command]
pub async fn install_version(app: AppHandle, version_id: String) -> Result<(), String> {
    launcher::install_version(&version_id, move |progress| {
        let _ = app.emit("download-progress", &progress);
    })
    .await
    .map_err(String::from)
}

#[tauri::command]
pub async fn launch_game(app: AppHandle, version_id: String) -> Result<(), String> {
    let progress_app = app.clone();
    let log_app = app.clone();
    let exit_app = app;

    launcher::launch_game(
        &version_id,
        move |progress| {
            let _ = progress_app.emit("download-progress", &progress);
        },
        move |log_event| {
            let _ = log_app.emit("game-log", &log_event);
        },
        move |exit_event| {
            let _ = exit_app.emit("game-exit", &exit_event);
        },
    )
    .await
    .map_err(String::from)
}
