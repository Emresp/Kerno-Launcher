//! Frontend'e açılan Tauri IPC komutları (PLAN.md Bölüm 4 sözleşmesi + v0.2.0 / v0.3.0 eklemeleri).

use tauri::{AppHandle, Emitter, State};

use crate::core::launcher::LauncherCacheState;
use crate::core::{config, launcher};
use crate::infra::{java, mojang};
use crate::models::{Config, JavaVersionStatus, ManagedRuntimeInfo, VersionSummary};

#[tauri::command]
pub fn load_config() -> Config {
    config::load_config()
}

#[tauri::command]
pub fn save_config(state: State<'_, LauncherCacheState>, config: Config) -> Result<(), String> {
    config::save_config(&config).map_err(String::from)?;
    state.invalidate_managed_java_cache();
    Ok(())
}

#[tauri::command]
pub async fn fetch_versions(
    state: State<'_, LauncherCacheState>,
) -> Result<Vec<VersionSummary>, String> {
    let versions = mojang::fetch_release_versions()
        .await
        .map_err(String::from)?;
    state.cache_version_urls(&versions);
    Ok(versions)
}

#[tauri::command]
pub fn list_installed_versions() -> Vec<String> {
    launcher::list_installed_versions()
}

#[tauri::command]
pub async fn check_java(required_major: u32) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || java::check_java_path(required_major))
        .await
        .map_err(|e| format!("Java kontrolü başarısız oldu: {e}"))
}

#[tauri::command]
pub async fn check_java_for_version(
    state: State<'_, LauncherCacheState>,
    version_id: String,
    force_refresh: Option<bool>,
) -> Result<JavaVersionStatus, String> {
    launcher::check_java_for_version(&state, &version_id, force_refresh.unwrap_or(false))
        .await
        .map_err(String::from)
}

#[tauri::command]
pub async fn install_java_runtime(
    app: AppHandle,
    state: State<'_, LauncherCacheState>,
    component: String,
) -> Result<ManagedRuntimeInfo, String> {
    launcher::install_java_runtime(&state, &component, move |progress| {
        let _ = app.emit("java-runtime-progress", &progress);
    })
    .await
    .map_err(String::from)
}

#[tauri::command]
pub async fn list_managed_runtimes() -> Result<Vec<ManagedRuntimeInfo>, String> {
    launcher::list_managed_runtimes()
        .await
        .map_err(String::from)
}

#[tauri::command]
pub async fn delete_managed_runtime(
    state: State<'_, LauncherCacheState>,
    component: String,
) -> Result<(), String> {
    launcher::delete_managed_runtime(&state, &component)
        .await
        .map_err(String::from)
}

#[tauri::command]
pub fn open_game_dir() -> Result<(), String> {
    launcher::open_game_dir().map_err(String::from)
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
pub async fn launch_game(
    app: AppHandle,
    state: State<'_, LauncherCacheState>,
    version_id: String,
) -> Result<(), String> {
    let progress_app = app.clone();
    let log_app = app.clone();
    let exit_app = app;

    launcher::launch_game(
        &state,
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
