// PodBox — Tauri main entry point
mod devices;
mod media;
mod api;
mod utils;

use tauri;

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|_app| {
            // Load settings on startup
            let _settings = utils::storage::init_settings();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Device operations
            devices::discovery::find_all,
            devices::discovery::get_device_info,
            devices::discovery::refresh_devices,
            devices::rockwheel::rockwheel_logs,
            // Media operations
            media::tags::list_music,
            media::tags::read_tag,
            media::tags::write_tag,
            // API/Shop operations
            api::shop::get_shop_catalog,
            api::shop::purchase_track,
        ])
        .run(tauri::generate_context!())
        .expect("error while running PodBox");
}
