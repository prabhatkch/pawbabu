use crate::store::{broadcast_data, persist_data, AppState};
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub struct TrayState {
    pub dnd_item: CheckMenuItem<tauri::Wry>,
    pub sound_item: CheckMenuItem<tauri::Wry>,
}

pub fn show_manager_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("manager") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn setup_tray(app: &AppHandle, initial_dnd: bool, initial_sound: bool) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open Pawbabu", true, None::<&str>)?;
    let dnd_item = CheckMenuItem::with_id(
        app,
        "dnd",
        "Do Not Disturb",
        true,
        initial_dnd,
        None::<&str>,
    )?;
    let sound_item = CheckMenuItem::with_id(
        app,
        "sound",
        "Sound Effects",
        true,
        initial_sound,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Pawbabu", true, None::<&str>)?;

    let menu = Menu::with_items(app, &[&open_item, &dnd_item, &sound_item, &quit_item])?;

    app.manage(TrayState {
        dnd_item: dnd_item.clone(),
        sound_item: sound_item.clone(),
    });

    let icon = app
        .default_window_icon()
        .cloned()
        .expect("default window icon must exist");

    TrayIconBuilder::with_id("pawbabu-tray")
        .icon(icon)
        .tooltip("Pawbabu — Desktop Task Buddy")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_manager_window(app),
            "dnd" => {
                let state = app.state::<AppState>();
                let updated = {
                    let mut data = state.data.lock().expect("AppData mutex poisoned");
                    data.settings.dnd = !data.settings.dnd;
                    let _ = persist_data(&state.data_path, &data);
                    data.clone()
                };
                if let Some(tray) = app.try_state::<TrayState>() {
                    let _ = tray.dnd_item.set_checked(updated.settings.dnd);
                }
                broadcast_data(app, &updated);
            }
            "sound" => {
                let state = app.state::<AppState>();
                let updated = {
                    let mut data = state.data.lock().expect("AppData mutex poisoned");
                    data.settings.sound = !data.settings.sound;
                    let _ = persist_data(&state.data_path, &data);
                    data.clone()
                };
                if let Some(tray) = app.try_state::<TrayState>() {
                    let _ = tray.sound_item.set_checked(updated.settings.sound);
                }
                broadcast_data(app, &updated);
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_manager_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}
