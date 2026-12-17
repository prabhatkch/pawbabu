use crate::models::ReminderPayload;
use crate::store::AppState;
use chrono::{DateTime, Local, NaiveDateTime, TimeZone};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

fn parse_local_timestamp(raw: &str) -> Option<DateTime<Local>> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Local));
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M:%S") {
        return Local.from_local_datetime(&naive).single();
    }
    if let Ok(naive) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%dT%H:%M") {
        return Local.from_local_datetime(&naive).single();
    }
    None
}

pub fn check_due_reminders(app: &AppHandle) {
    let state = app.state::<AppState>();
    let now = Local::now();

    let (sound_enabled, user_name, due_items): (bool, String, Vec<ReminderPayload>) = {
        let data = state.data.lock().expect("AppData mutex poisoned");
        if data.settings.dnd {
            return;
        }
        let mut dispatched = state
            .dispatched_reminders
            .lock()
            .expect("dispatched mutex poisoned");

        let mut list = Vec::new();
        for task in &data.tasks {
            if task.done || !task.reminder_enabled {
                continue;
            }
            if dispatched.contains(&task.id) {
                continue;
            }

            let target_ts = task
                .snoozed_until
                .as_deref()
                .and_then(parse_local_timestamp)
                .or_else(|| parse_local_timestamp(&task.due_at));

            if let Some(due_dt) = target_ts {
                if due_dt <= now {
                    dispatched.insert(task.id.clone());
                    list.push(ReminderPayload {
                        task_id: task.id.clone(),
                        title: task.title.clone(),
                        pet: task.pet.clone(),
                        due_at: task.due_at.clone(),
                    });
                }
            }
        }
        (data.settings.sound, data.settings.user_name.trim().to_string(), list)
    };

    if due_items.is_empty() {
        return;
    }

    if sound_enabled {
        crate::sound::play_native_chime();
    }

    let pet_visible = app
        .get_webview_window("pet")
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);

    for item in due_items {
        if pet_visible {
            let _ = app.emit_to("pet", "pawbabu://reminder", item.clone());
        } else {
            let body = if user_name.is_empty() {
                format!("{} — Time to check in!", item.title)
            } else {
                format!("Hey {}! {} — Time to check in!", user_name, item.title)
            };
            let _ = app
                .notification()
                .builder()
                .title("Pawbabu Reminder")
                .body(body)
                .show();
        }
    }
}

pub fn spawn_scheduler(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // Check missed reminders immediately on startup
        check_due_reminders(&app);

        let mut interval = tokio::time::interval(Duration::from_secs(15));
        loop {
            interval.tick().await;
            check_due_reminders(&app);
        }
    });
}
