use crate::models::AppData;
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};

pub struct AppState {
    pub data: Mutex<AppData>,
    pub dispatched_reminders: Mutex<HashSet<String>>,
    pub data_path: PathBuf,
}

pub fn load_or_init_data(app: &AppHandle) -> (AppData, PathBuf) {
    let dir = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("pawbabu"));

    if let Err(err) = fs::create_dir_all(&dir) {
        eprintln!("Failed to create app data dir: {err}");
    }

    let path = dir.join("pawbabu-data.json");
    if path.exists() {
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(parsed) = serde_json::from_str::<AppData>(&raw) {
                return (parsed, path);
            }
        }
    }

    let initial = AppData::default();
    let _ = persist_data(&path, &initial);
    (initial, path)
}

pub fn persist_data(path: &PathBuf, data: &AppData) -> Result<(), String> {
    let json = serde_json::to_string_pretty(data).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn broadcast_data(app: &AppHandle, data: &AppData) {
    let _ = app.emit("pawbabu://data-updated", data.clone());
}
