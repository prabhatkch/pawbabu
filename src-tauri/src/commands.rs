use crate::models::{AppData, AppSettings, ReminderPayload, TaskItem};
use crate::store::{broadcast_data, persist_data, AppState};
use crate::tray::{set_pet_window_visible, show_manager_window, TrayState};
use chrono::{Duration, Local, NaiveDateTime};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;
use uuid::Uuid;

fn next_repeat_due(due_at: &str, repeat: &str) -> Option<String> {
    let parsed = NaiveDateTime::parse_from_str(due_at, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(due_at, "%Y-%m-%dT%H:%M"))
        .ok()?;
    let next = match repeat {
        "daily" => parsed + Duration::days(1),
        "weekly" => parsed + Duration::weeks(1),
        _ => return None,
    };
    Some(next.format("%Y-%m-%dT%H:%M:%S").to_string())
}

#[tauri::command]
pub fn get_app_data(state: State<AppState>) -> AppData {
    state.data.lock().expect("AppData mutex poisoned").clone()
}

#[tauri::command]
pub fn save_task(app: AppHandle, state: State<AppState>, mut task: TaskItem) -> Result<AppData, String> {
    if task.id.trim().is_empty() {
        task.id = Uuid::new_v4().to_string();
    }
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        let mut dispatched = state
            .dispatched_reminders
            .lock()
            .expect("dispatched mutex poisoned");
        dispatched.remove(&task.id);

        if let Some(existing) = data.tasks.iter_mut().find(|t| t.id == task.id) {
            *existing = task;
        } else {
            data.tasks.push(task);
        }
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn delete_task(app: AppHandle, state: State<AppState>, task_id: String) -> Result<AppData, String> {
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        data.tasks.retain(|t| t.id != task_id);
        state
            .dispatched_reminders
            .lock()
            .expect("dispatched mutex poisoned")
            .remove(&task_id);
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn toggle_task_reminder(app: AppHandle, state: State<AppState>, task_id: String) -> Result<AppData, String> {
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        if let Some(t) = data.tasks.iter_mut().find(|t| t.id == task_id) {
            t.reminder_enabled = !t.reminder_enabled;
            if t.reminder_enabled {
                state
                    .dispatched_reminders
                    .lock()
                    .expect("dispatched mutex poisoned")
                    .remove(&task_id);
            }
        }
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn complete_task(app: AppHandle, state: State<AppState>, task_id: String) -> Result<AppData, String> {
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        let mut dispatched = state
            .dispatched_reminders
            .lock()
            .expect("dispatched mutex poisoned");
        dispatched.remove(&task_id);

        if let Some(t) = data.tasks.iter_mut().find(|t| t.id == task_id) {
            if t.repeat == "daily" || t.repeat == "weekly" {
                if let Some(next_due) = next_repeat_due(&t.due_at, &t.repeat) {
                    t.due_at = next_due;
                    t.snoozed_until = None;
                    t.done = false;
                } else {
                    t.done = true;
                }
            } else {
                t.done = !t.done;
                t.snoozed_until = None;
            }
        }
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn snooze_task(
    app: AppHandle,
    state: State<AppState>,
    task_id: String,
    minutes: Option<u32>,
) -> Result<AppData, String> {
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        let mins = minutes.unwrap_or(data.settings.snooze_minutes).max(1) as i64;
        let snooze_ts = (Local::now() + Duration::minutes(mins))
            .format("%Y-%m-%dT%H:%M:%S")
            .to_string();

        if let Some(t) = data.tasks.iter_mut().find(|t| t.id == task_id) {
            t.snoozed_until = Some(snooze_ts);
        }
        state
            .dispatched_reminders
            .lock()
            .expect("dispatched mutex poisoned")
            .remove(&task_id);

        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn dismiss_reminder(app: AppHandle, state: State<AppState>, task_id: String) -> Result<AppData, String> {
    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        if let Some(t) = data.tasks.iter_mut().find(|t| t.id == task_id) {
            t.reminder_enabled = false;
            t.snoozed_until = None;
        }
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn update_settings(
    app: AppHandle,
    state: State<AppState>,
    settings: AppSettings,
) -> Result<AppData, String> {
    let autostart_manager = app.autolaunch();
    if settings.autostart {
        let _ = autostart_manager.enable();
    } else {
        let _ = autostart_manager.disable();
    }

    set_pet_window_visible(&app, settings.pet_visible);

    if let Some(tray) = app.try_state::<TrayState>() {
        let _ = tray.dnd_item.set_checked(settings.dnd);
        let _ = tray.sound_item.set_checked(settings.sound);
        let _ = tray.pet_visible_item.set_checked(settings.pet_visible);
    }

    let updated = {
        let mut data = state.data.lock().expect("AppData mutex poisoned");
        data.settings = settings;
        persist_data(&state.data_path, &data)?;
        data.clone()
    };
    broadcast_data(&app, &updated);
    Ok(updated)
}

#[tauri::command]
pub fn open_manager_window(app: AppHandle) {
    show_manager_window(&app);
}

#[tauri::command]
pub fn trigger_test_reminder(app: AppHandle, state: State<AppState>) {
    let (pet, sound_enabled) = {
        let data = state.data.lock().expect("AppData mutex poisoned");
        (data.settings.default_pet.clone(), data.settings.sound)
    };
    if sound_enabled {
        crate::sound::play_native_chime();
    }
    let payload = ReminderPayload {
        task_id: "preview".to_string(),
        title: "Time to stretch! 🐾".to_string(),
        pet,
        due_at: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
    };
    let _ = app.emit_to("pet", "pawbabu://reminder", payload);
}
