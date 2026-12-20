pub mod commands;
pub mod core;
pub mod error;
pub mod infra;
pub mod models;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::load_config,
            commands::save_config,
            commands::fetch_versions,
            commands::check_java,
            commands::install_version,
            commands::launch_game,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Kerno");
}
