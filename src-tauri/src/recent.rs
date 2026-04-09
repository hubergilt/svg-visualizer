//! Persistent recent-files list at $XDG_DATA_HOME/svg-visualizer/recent.json

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

const MAX: usize = 10;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RecentFiles(Vec<String>);

impl RecentFiles {
    fn store_path(app: &AppHandle) -> Option<std::path::PathBuf> {
        app.path().app_data_dir().ok().map(|d| d.join("recent.json"))
    }

    pub fn load(app: &AppHandle) -> Self {
        let Some(path) = Self::store_path(app) else { return Self::default() };
        std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, app: &AppHandle) {
        let Some(path) = Self::store_path(app) else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string(self) {
            let _ = std::fs::write(&path, json);
        }
    }

    pub fn add(&mut self, file: &str) {
        self.0.retain(|f| f != file);
        self.0.insert(0, file.to_owned());
        self.0.truncate(MAX);
    }

    pub fn list(&self) -> &[String] {
        &self.0
    }
}
