use crate::models::AppStorage;
use std::fs;
use std::path::PathBuf;

fn storage_path() -> PathBuf {
    if let Some(proj) = directories::ProjectDirs::from("dk", "guitarcoach", "GuitarSpeedCoach") {
        let dir = proj.data_dir();
        let _ = fs::create_dir_all(dir);
        return dir.join("storage.json");
    }
    PathBuf::from("guitar_speed_coach_storage.json")
}

pub fn load_storage() -> AppStorage {
    let path = storage_path();
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(data) = serde_json::from_str::<AppStorage>(&content) {
            return data;
        }
    }
    AppStorage::default()
}

pub fn save_storage(storage: &AppStorage) {
    let path = storage_path();
    if let Ok(json) = serde_json::to_string_pretty(storage) {
        let _ = fs::write(path, json);
    }
}
