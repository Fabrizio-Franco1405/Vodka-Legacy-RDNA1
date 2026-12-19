use crate::theme::Theme;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LauncherConfig {
    pub vodka_dir: String,
    pub game_dir: String,
    pub proton_bin: String,
    pub steam_root: String,
    pub console_profile: String,
    pub display_mode: String,
    pub resolution: String,
    pub shadow_mode: String,
    pub stream_budget_mb: u32,
    pub lazy_pipelines: bool,
    pub no_hold: bool,
    #[serde(default)]
    pub theme: Theme,
    pub env_overrides: BTreeMap<String, String>,
    #[serde(default)]
    pub total_playtime_secs: u64,
    #[serde(default)]
    pub last_played_epoch: Option<u64>,
}

fn read_env_file() -> (Option<String>, Option<String>, Option<String>) {
    let candidates = [
        PathBuf::from("scripts/linux/linux-config.env"),
        PathBuf::from("../scripts/linux/linux-config.env"),
    ];
    let mut vodka = None;
    let mut game = None;
    let mut proton = None;
    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(path) {
            for line in raw.lines() {
                let line = line.trim();
                if let Some((k, v)) = line.split_once("=") {
                    let val = v.trim().trim_matches(char::from(34)).trim_matches(char::from(39)).to_string();
                    match k.trim() {
                        "VODKA_DIR" if !val.is_empty() => vodka = Some(val),
                        "GAME_DIR" if !val.is_empty() => game = Some(val),
                        "PROTON_BIN" if !val.is_empty() => proton = Some(val),
                        _ => {}
                    }
                }
            }
            break;
        }
    }
    (vodka, game, proton)
}

impl Default for LauncherConfig {
    fn default() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".into());
        let (auto_vodka, auto_game, auto_proton) = read_env_file();
        Self {
            vodka_dir: auto_vodka.unwrap_or_default(),
            game_dir: auto_game.unwrap_or_default(),
            proton_bin: auto_proton.unwrap_or_else(|| {
                format!("{home}/.local/share/Steam/steamapps/common/Proton - Experimental/proton")
            }),
            steam_root: format!("{home}/.local/share/Steam"),
            console_profile: "series-s".into(),
            display_mode: "borderless".into(),
            resolution: "1920x1080".into(),
            shadow_mode: "0".into(),
            stream_budget_mb: 0,
            lazy_pipelines: false,
            no_hold: false,
            theme: Theme::Ember,
            env_overrides: BTreeMap::new(),
            total_playtime_secs: 0,
            last_played_epoch: None,
        }
    }
}

impl LauncherConfig {
    pub fn config_path() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
            });
        base.join("vodka-linux-launcher").join("config.json")
    }

    pub fn load_from(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&raw).map_err(|e| e.to_string())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let data = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, data).map_err(|e| e.to_string())
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(mut cfg) = Self::load_from(&path) {
            let (av, ag, ap) = read_env_file();
            if cfg.vodka_dir.is_empty() { if let Some(v) = av { cfg.vodka_dir = v; } }
            if cfg.game_dir.is_empty() { if let Some(g) = ag { cfg.game_dir = g; } }
            if cfg.proton_bin.is_empty() { if let Some(p) = ap { cfg.proton_bin = p; } }
            if !cfg.vodka_dir.is_empty() {
                let ini = crate::settings_ini::settings_ini_path(&cfg.vodka_dir);
                let ini_newer = std::fs::metadata(&ini)
                    .and_then(|m| m.modified())
                    .ok()
                    .zip(std::fs::metadata(&path).and_then(|m| m.modified()).ok())
                    .is_none_or(|(im, cm)| im >= cm);
                if ini_newer {
                    let _ = crate::settings_ini::import_from_ini(&ini, &mut cfg.env_overrides);
                }
            }
            return cfg;
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::config_path())?;
        if !self.vodka_dir.is_empty() && Path::new(&self.vodka_dir).is_dir() {
            let ini = crate::settings_ini::settings_ini_path(&self.vodka_dir);
            let _ = crate::settings_ini::export_to_ini(&ini, &self.env_overrides);
        }
        Ok(())
    }
}
