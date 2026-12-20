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
            commands::open_game_dir,
            commands::install_version,
            commands::launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kerno");
}
