use crate::store::{broadcast_data, persist_data, AppState};
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub struct TrayState {
    pub dnd_item: CheckMenuItem<tauri::Wry>,
    pub sound_item: CheckMenuItem<tauri::Wry>,
    pub pet_visible_item: CheckMenuItem<tauri::Wry>,
}

pub fn set_pet_window_visible(app: &AppHandle, visible: bool) {
    if let Some(win) = app.get_webview_window("pet") {
        if visible {
            let _ = win.show();
        } else {
            let _ = win.hide();
        }
    }
}

pub fn show_manager_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("manager") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn setup_tray(
    app: &AppHandle,
    initial_dnd: bool,
    initial_sound: bool,
    initial_pet_visible: bool,
) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open Pawbabu", true, None::<&str>)?;
    let pet_visible_item = CheckMenuItem::with_id(
        app,
        "pet_visible",
        "Show Desktop Pet",
        true,
        initial_pet_visible,
        None::<&str>,
    )?;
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

    let menu = Menu::with_items(
        app,
        &[
            &open_item,
            &pet_visible_item,
            &dnd_item,
            &sound_item,
            &quit_item,
        ],
    )?;

    app.manage(TrayState {
        dnd_item: dnd_item.clone(),
        sound_item: sound_item.clone(),
        pet_visible_item: pet_visible_item.clone(),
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
            "pet_visible" => {
                let state = app.state::<AppState>();
                let updated = {
                    let mut data = state.data.lock().expect("AppData mutex poisoned");
                    data.settings.pet_visible = !data.settings.pet_visible;
                    let _ = persist_data(&state.data_path, &data);
                    data.clone()
                };
                set_pet_window_visible(app, updated.settings.pet_visible);
                if let Some(tray) = app.try_state::<TrayState>() {
                    let _ = tray.pet_visible_item.set_checked(updated.settings.pet_visible);
                }
                broadcast_data(app, &updated);
            }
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
