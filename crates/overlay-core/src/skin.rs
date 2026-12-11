use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkinMode {
    StateSprites,
    Layered,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkinManifest {
    pub id: String,
    pub name: String,
    pub mode: SkinMode,
    #[serde(default = "default_aspect")]
    pub aspect_ratio: f32,
    #[serde(default)]
    pub sprites: HashMap<String, Option<String>>,
}

fn default_aspect() -> f32 {
    1.0
}

#[derive(Debug, Clone)]
pub struct LoadedSkin {
    pub manifest: SkinManifest,
    pub root_dir: PathBuf,
}

impl LoadedSkin {
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let manifest_path = dir.join("skin.json");
        let raw = fs::read_to_string(&manifest_path)
            .map_err(|e| format!("Failed to read {}: {}", manifest_path.display(), e))?;
        let manifest: SkinManifest = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid skin.json in {}: {}", dir.display(), e))?;
        Ok(Self {
            manifest,
            root_dir: dir.to_path_buf(),
        })
    }

    /// Resolves the best sprite key for combinatorial state-sprite packs like `classic-mouse`.
    pub fn resolve_state_sprite_key(
        lmb: bool,
        mmb: bool,
        rmb: bool,
        scroll_up: bool,
        scroll_down: bool,
    ) -> &'static str {
        if scroll_up {
            return "scroll_up";
        }
        if scroll_down {
            return "scroll_down";
        }
        match (lmb, mmb, rmb) {
            (true, true, true) => "lmb_mmb_rmb",
            (true, true, false) => "lmb_mmb",
            (true, false, true) => "lmb_rmb",
            (false, true, true) => "mmb_rmb",
            (true, false, false) => "lmb",
            (false, true, false) => "mmb",
            (false, false, true) => "rmb",
            (false, false, false) => "idle",
        }
    }

    pub fn sprite_path(&self, key: &str) -> Option<PathBuf> {
        self.manifest
            .sprites
            .get(key)
            .and_then(|v| v.as_ref())
            .map(|file| self.root_dir.join(file))
    }
}
