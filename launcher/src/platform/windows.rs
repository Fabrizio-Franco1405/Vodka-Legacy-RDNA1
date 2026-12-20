use crate::config::LauncherConfig;
use crate::proton::{self, LaunchSpec};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const BADGE_LABEL: &str = "WINDOWS NATIVE";
pub const WINDOW_TITLE: &str = "VODKA Windows Launcher";

pub fn config_path() -> PathBuf {
    let base = std::env::var("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("vodka-launcher").join("config.json")
}

pub fn validate_paths(cfg: &LauncherConfig) -> Result<(), String> {
    if cfg.vodka_dir.trim().is_empty() {
        return Err("Vodka directory is empty.".into());
    }
    if !Path::new(&cfg.vodka_dir).join("vodka.exe").is_file() {
        return Err(format!("vodka.exe not found in {}", cfg.vodka_dir));
    }
    if cfg.game_dir.trim().is_empty() {
        return Err("Game directory is empty.".into());
    }
    if !Path::new(&cfg.game_dir).join("game_scarlett_master.exe").is_file() {
        return Err(format!("game_scarlett_master.exe not found in {}", cfg.game_dir));
    }
    Ok(())
}

pub fn build_launch_spec(cfg: &LauncherConfig, prepare_only: bool) -> Result<LaunchSpec, String> {
    validate_paths(cfg)?;

    let vodka_exe = Path::new(&cfg.vodka_dir).join("vodka.exe");
    let game_exe = Path::new(&cfg.game_dir).join("game_scarlett_master.exe");

    let mut args = Vec::new();
    let profile = match cfg.console_profile.as_str() {
        "series-x" => "series-x",
        _ => "series-s",
    };
    args.push("--console".into());
    args.push(profile.into());

    if prepare_only {
        args.push("--prepare-shaders".into());
    } else {
        if cfg.lazy_pipelines {
            args.push("--lazy-pipelines".into());
        }
        if cfg.no_hold {
            args.push("--no-hold".into());
        }
    }
    args.push(game_exe.to_string_lossy().to_string());

    let mut env = BTreeMap::new();
    let cache_dir = Path::new(&cfg.vodka_dir).join("cache");
    let shader_replace = Path::new(&cfg.vodka_dir).join("shader-replace");
    env.insert("LARP_CACHE_DIR".into(), cache_dir.to_string_lossy().to_string());
    env.insert("LARP_SHADER_REPLACE".into(), shader_replace.to_string_lossy().to_string());

    if !cfg.display_mode.is_empty() {
        env.insert("LARP_DISPLAY_MODE".into(), cfg.display_mode.clone());
    }
    if !cfg.resolution.trim().is_empty() {
        env.insert("LARP_RESOLUTION".into(), cfg.resolution.trim().to_string());
    }
    if !cfg.shadow_mode.trim().is_empty() {
        env.insert("LARP_SKIP_SHADOW_MESH".into(), cfg.shadow_mode.trim().to_string());
    }
    if cfg.stream_budget_mb > 0 {
        env.insert("LARP_STREAM_BUDGET_MB".into(), cfg.stream_budget_mb.to_string());
    }
    for (k, v) in &cfg.env_overrides {
        if !v.trim().is_empty() {
            env.insert(k.clone(), v.clone());
        }
    }

    Ok(LaunchSpec {
        program: vodka_exe.to_string_lossy().to_string(),
        cwd: cfg.vodka_dir.clone(),
        args,
        env,
    })
}

pub fn is_vodka_running() -> bool {
    Command::new("tasklist")
        .args(["/FI", "IMAGENAME eq vodka.exe", "/NH"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_ascii_lowercase().contains("vodka.exe"))
        .unwrap_or(false)
}

pub fn is_game_busy() -> bool {
    proton::is_launch_active() || is_vodka_running()
}

pub fn launch_vodka_async<F>(cfg: LauncherConfig, prepare_only: bool, on_event: F) -> bool
where
    F: Fn(Result<String, String>, bool) + Send + 'static,
{
    if !proton::try_acquire_launch() {
        return false;
    }
    std::thread::spawn(move || {
        let spec = match build_launch_spec(&cfg, prepare_only) {
            Ok(s) => s,
            Err(e) => {
                proton::release_launch();
                on_event(Err(e), false);
                return;
            }
        };
        let _ = crate::settings_ini::export_to_ini(
            &crate::settings_ini::settings_ini_path(&cfg.vodka_dir),
            &cfg.env_overrides,
        );
        let mut cmd = Command::new(&spec.program);
        cmd.current_dir(&spec.cwd)
            .args(&spec.args)
            .envs(&spec.env)
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        match cmd.spawn() {
            Ok(mut child) => {
                on_event(Ok("Running...".into()), true);
                let _ = child.wait();
                proton::release_launch();
                on_event(Ok("__DONE__".into()), false);
            }
            Err(e) => {
                proton::release_launch();
                on_event(Err(format!("Failed to launch vodka.exe: {e}")), false);
            }
        }
    });
    true
}
