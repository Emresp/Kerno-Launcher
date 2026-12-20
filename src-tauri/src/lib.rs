pub mod commands;
pub mod core;
pub mod error;
pub mod infra;
pub mod models;

use crate::core::launcher::LauncherCacheState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(LauncherCacheState::default())
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::save_config,
            commands::fetch_versions,
            commands::list_installed_versions,
            commands::check_java,
            commands::check_java_for_version,
            commands::install_java_runtime,
            commands::list_managed_runtimes,
            commands::delete_managed_runtime,
            commands::open_game_dir,
            commands::list_profiles,
            commands::create_profile,
            commands::update_profile,
            commands::delete_profile,
            commands::open_profile_dir,
            commands::check_for_updates,
            commands::install_version,
            commands::launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kerno");
}
