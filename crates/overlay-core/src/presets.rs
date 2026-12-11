use crate::config::AppConfig;
use std::fs;
use std::path::{Path, PathBuf};

pub fn presets_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("presets")
}

pub fn list_presets(base_dir: &Path) -> Vec<String> {
    let dir = presets_dir(base_dir);
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    names.push(stem.to_string());
                }
            }
        }
    }
    names.sort();
    names
}

pub fn save_preset(base_dir: &Path, name: &str, config: &AppConfig) -> Result<PathBuf, String> {
    let safe: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == ' ')
        .collect();
    let trimmed = safe.trim();
    if trimmed.is_empty() {
        return Err("Preset name cannot be empty".to_string());
    }
    let dir = presets_dir(base_dir);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let path = dir.join(format!("{trimmed}.json"));
    config.save(&path)?;
    Ok(path)
}

pub fn load_preset(base_dir: &Path, name: &str) -> Result<AppConfig, String> {
    let path = presets_dir(base_dir).join(format!("{name}.json"));
    let raw = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    serde_json::from_str::<AppConfig>(&raw).map_err(|e| e.to_string())
}

pub fn delete_preset(base_dir: &Path, name: &str) -> Result<(), String> {
    let path = presets_dir(base_dir).join(format!("{name}.json"));
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}
