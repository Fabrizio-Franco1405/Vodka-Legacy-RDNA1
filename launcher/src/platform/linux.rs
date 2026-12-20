use crate::config::LauncherConfig;
use crate::proton::{self, LaunchSpec};
use std::path::PathBuf;

pub const BADGE_LABEL: &str = "LINUX NATIVE";
pub const WINDOW_TITLE: &str = "VODKA Linux Launcher";

pub fn config_path() -> PathBuf {
    let base = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
        });
    base.join("vodka-linux-launcher").join("config.json")
}

pub fn validate_paths(cfg: &LauncherConfig) -> Result<(), String> {
    proton::validate_paths(cfg)
}

pub fn build_launch_spec(cfg: &LauncherConfig, prepare_only: bool) -> Result<LaunchSpec, String> {
    proton::build_launch_spec(cfg, prepare_only)
}

pub fn is_game_busy() -> bool {
    proton::is_game_busy()
}

pub fn launch_vodka_async<F>(cfg: LauncherConfig, prepare_only: bool, on_event: F) -> bool
where
    F: Fn(Result<String, String>, bool) + Send + 'static,
{
    proton::launch_vodka_async(cfg, prepare_only, on_event)
}
