pub mod instances;
pub mod panels;
pub mod state;
pub mod updates;

use state::AppState;
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            instances::instances,
            instances::instance_get,
            instances::instance_mods,
            instances::instance_create,
            instances::instance_delete,
            instances::instance_rename,
            instances::instance_duplicate,
            instances::instance_set_version,
            instances::instance_add_mod,
            instances::instance_remove_mod,
            instances::instance_set_memory,
            instances::instance_set_java_args,
            instances::instance_set_picture,
            instances::mods_search,
            instances::mods_installed,
            instances::mods_install,
            instances::mods_update_all,
            instances::packs_search,
            instances::pack_versions,
            instances::pack_install,
            instances::pack_update,
            instances::pack_import,
            instances::instance_export,
            instances::instance_check_manual,
            instances::instance_drop_own,
            instances::instance_log,
            instances::instance_launch,
            instances::join,
            instances::sync,
            instances::notify,
            instances::running,
            instances::defaults,
            instances::minecraft_versions,
            instances::bedrock_installed,
            instances::bedrock_start,
            instances::loader_versions,
            instances::open_mods_folder,
            instances::open_game_folder,
            instances::instance_copy_settings,
            instances::worlds_list,
            instances::worlds_change,
            instances::open_instance_folder,
            panels::servers,
            panels::panels,
            panels::panel_pair_start,
            panels::open_pairing_page,
            panels::panel_pair_poll,
            panels::panel_pair_cancel,
            panels::panel_remove,
            panels::settings_get,
            panels::settings_set,
            panels::open_page,
            panels::account_sign_in_start,
            panels::account_sign_in_poll,
            panels::account_sign_out,
            panels::account_skin,
            panels::account_set_cape,
            panels::skins_list,
            panels::skins_add,
            panels::skins_update,
            panels::skins_remove,
            panels::skins_wear,
            panels::skins_keep_current,
            panels::open_skins_folder,
            updates::app_version,
            updates::update_check,
            updates::update_install,
        ])
        .setup(|app| {
            app.manage(AppState {
                client: portal_core::http_client(),
                paths: portal_core::Paths::new()?,
                busy: Mutex::new(HashSet::new()),
                running: Mutex::new(HashMap::new()),
                presence: Default::default(),
                pairing: Mutex::new(None),
                pairings: Default::default(),
                sign_in: Mutex::new(None),
            });
            instances::refresh_presence(app.handle());
            instances::open_from_notifications(app.handle());
            // The page shows the window once it is drawn. Should the page never get that far, show it anyway.
            let window = app.get_webview_window("main");
            // The window in tauri.conf.json is wider than a small laptop screen: there it shrinks to fit.
            if let Some(w) = &window && let (Ok(Some(monitor)), Ok(size)) = (w.current_monitor(), w.inner_size()) {
                let scale = monitor.scale_factor();
                let (screen, size) = (monitor.size().to_logical::<f64>(scale), size.to_logical::<f64>(scale));
                let fit = tauri::LogicalSize::new(size.width.min(screen.width * 0.9), size.height.min(screen.height * 0.9));
                if fit != size {
                    let _ = w.set_size(fit);
                    let _ = w.center();
                }
            }
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(3));
                if let Some(window) = window {
                    let _ = window.show();
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                instances::record_open_runs(app);
            }
        });
}
