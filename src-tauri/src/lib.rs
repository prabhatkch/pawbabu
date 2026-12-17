mod commands;
mod models;
mod scheduler;
mod sound;
mod store;
mod tray;

use crate::store::{load_or_init_data, AppState};
use std::collections::HashSet;
use std::sync::Mutex;
use tauri::{Manager, WindowEvent};
use tauri_plugin_autostart::MacosLauncher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let handle = app.handle();
            let (initial_data, data_path) = load_or_init_data(handle);
            let initial_dnd = initial_data.settings.dnd;
            let initial_sound = initial_data.settings.sound;
            let initial_pet_visible = initial_data.settings.pet_visible;

            app.manage(AppState {
                data: Mutex::new(initial_data),
                dispatched_reminders: Mutex::new(HashSet::new()),
                data_path,
            });

            tray::setup_tray(handle, initial_dnd, initial_sound, initial_pet_visible)?;
            tray::set_pet_window_visible(handle, initial_pet_visible);
            scheduler::spawn_scheduler(handle.clone());

            // Keep Pawbabu running in the background when the manager window is closed
            if let Some(manager_win) = app.get_webview_window("manager") {
                let win_clone = manager_win.clone();
                manager_win.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        let _ = win_clone.hide();
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_data,
            commands::save_task,
            commands::delete_task,
            commands::toggle_task_reminder,
            commands::complete_task,
            commands::snooze_task,
            commands::dismiss_reminder,
            commands::update_settings,
            commands::open_manager_window,
            commands::trigger_test_reminder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Pawbabu");
}
