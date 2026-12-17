use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    pub due_at: String,
    pub repeat: String, // "none" | "daily" | "weekly"
    pub pet: String,    // "cat" | "dog" | "elephant" | "panda" | "mouse" | "deer"
    pub reminder_enabled: bool,
    pub done: bool,
    pub snoozed_until: Option<String>,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub default_pet: String,
    pub snooze_minutes: u32,
    pub autostart: bool,
    pub dnd: bool,
    pub sound: bool,
    pub pet_size: String, // "small" | "medium" | "large"
    #[serde(default = "default_true")]
    pub pet_visible: bool,
    #[serde(default)]
    pub user_name: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            default_pet: "cat".to_string(),
            snooze_minutes: 5,
            autostart: false,
            dnd: false,
            sound: true,
            pet_size: "medium".to_string(),
            pet_visible: true,
            user_name: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppData {
    pub settings: AppSettings,
    pub tasks: Vec<TaskItem>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            tasks: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderPayload {
    pub task_id: String,
    pub title: String,
    pub pet: String,
    pub due_at: String,
}
