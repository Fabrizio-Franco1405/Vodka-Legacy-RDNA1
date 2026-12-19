use crate::config::LauncherConfig;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchSpec {
    pub program: String,
    pub cwd: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
}

pub fn to_win_path(linux_path: &str) -> String {
    format!("Z:{}", linux_path.replace(char::from(47), "\\"))
}

pub fn validate_paths(cfg: &LauncherConfig) -> Result<(), String> {
    if cfg.vodka_dir.trim().is_empty() {
        return Err("La carpeta de Vodka está vacía.".into());
    }
    if !Path::new(&cfg.vodka_dir).join("vodka.exe").is_file() {
        return Err(format!("No se encontró vodka.exe en {}", cfg.vodka_dir));
    }
    if cfg.game_dir.trim().is_empty() {
        return Err("La carpeta del juego está vacía.".into());
    }
    if !Path::new(&cfg.game_dir).join("game_scarlett_master.exe").is_file() {
        return Err(format!("No se encontró game_scarlett_master.exe en {}", cfg.game_dir));
    }
    if !Path::new(&cfg.proton_bin).is_file() {
        return Err(format!("No se encontró el binario de Proton en {}", cfg.proton_bin));
    }
    if cfg.console_profile != "series-s" && cfg.console_profile != "series-x" {
        return Err(format!("Perfil de consola inválido: {}", cfg.console_profile));
    }
    Ok(())
}

pub fn build_launch_spec(cfg: &LauncherConfig, prepare_only: bool) -> Result<LaunchSpec, String> {
    validate_paths(cfg)?;

    let vodka_exe = Path::new(&cfg.vodka_dir).join("vodka.exe");
    let game_exe = Path::new(&cfg.game_dir).join("game_scarlett_master.exe");
    let compatdata = Path::new(&cfg.vodka_dir).join("compatdata");
    let data_dir = Path::new(&cfg.vodka_dir).join("data");
    let cache_dir = Path::new(&cfg.vodka_dir).join("cache");
    let log_file = Path::new(&cfg.vodka_dir).join("logs").join("vodka-runtime.log");

    let mut env = BTreeMap::new();
    env.insert("STEAM_COMPAT_DATA_PATH".into(), compatdata.to_string_lossy().into_owned());
    env.insert("STEAM_COMPAT_CLIENT_INSTALL_PATH".into(), cfg.steam_root.clone());
    env.insert("PROTON_ENABLE_WAYLAND".into(), "0".into());
    env.insert("VKD3D_FEATURE_LEVEL".into(), "12_1".into());
    env.insert("LARP_HOME".into(), to_win_path(&cfg.vodka_dir));
    env.insert("LARP_DATA_DIR".into(), to_win_path(&data_dir.to_string_lossy()));
    env.insert("LARP_CACHE_DIR".into(), to_win_path(&cache_dir.to_string_lossy()));
    env.insert("LARP_GAME_DIR".into(), to_win_path(&cfg.game_dir));
    env.insert("LARP_ALLOW_NO_RT".into(), "1".into());
    env.insert("LARP_SKIP_SHADOW_MESH".into(), cfg.shadow_mode.clone());
    env.insert("LARP_DISPLAY_MODE".into(), cfg.display_mode.clone());
    env.insert("LARP_DSP_REVERB".into(), "1".into());
    env.insert("LARP_LOG_FILE".into(), to_win_path(&log_file.to_string_lossy()));
    env.insert("LARP_PACK_COPIES".into(), "1".into());
    env.insert("LARP_KEEP_WORLD_LOAD".into(), "1".into());

    if !cfg.resolution.trim().is_empty() {
        env.insert("LARP_RESOLUTION".into(), cfg.resolution.trim().to_string());
    }
    if cfg.lazy_pipelines {
        env.insert("LARP_LAZY_PIPELINES".into(), "1".into());
    }
    if cfg.no_hold {
        env.insert("LARP_NO_HOLD".into(), "1".into());
    }

    let shader_replace = Path::new(&cfg.vodka_dir).join("shader-replace");
    if shader_replace.is_dir() {
        env.insert("LARP_SHADER_REPLACE".into(), to_win_path(&shader_replace.to_string_lossy()));
    }
    let fsr_dir = Path::new(&cfg.vodka_dir).join("fsr");
    if fsr_dir.is_dir() {
        env.insert("LARP_FSR_PATH".into(), to_win_path(&fsr_dir.to_string_lossy()));
    }

    for (k, v) in &cfg.env_overrides {
        if !v.trim().is_empty() {
            env.insert(k.clone(), v.clone());
        }
    }

    let existing_dll = env
        .get("WINEDLLOVERRIDES")
        .cloned()
        .or_else(|| std::env::var("WINEDLLOVERRIDES").ok())
        .unwrap_or_default();
    if !existing_dll.contains("d3dcompiler_47=") {
        let merged = if existing_dll.trim().is_empty() {
            "d3dcompiler_47=n,b".to_string()
        } else {
            format!("{};d3dcompiler_47=n,b", existing_dll.trim_end_matches(';'))
        };
        env.insert("WINEDLLOVERRIDES".into(), merged);
    }

    let mut args = vec!["run".into(), vodka_exe.to_string_lossy().into_owned()];
    if prepare_only {
        args.push("prepare-shaders".into());
        args.push(to_win_path(&cfg.game_dir));
    } else {
        args.push("run".into());
        args.push("--execute".into());
        args.push("--console".into());
        args.push(cfg.console_profile.clone());
        if cfg.stream_budget_mb > 0 {
            args.push("--stream-budget".into());
            args.push(cfg.stream_budget_mb.to_string());
        }
        args.push(to_win_path(&game_exe.to_string_lossy()));
    }

    Ok(LaunchSpec {
        program: cfg.proton_bin.clone(),
        cwd: cfg.vodka_dir.clone(),
        args,
        env,
    })
}

static LAUNCH_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn is_vodka_running() -> bool {
    let my_pid = std::process::id();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(pid) = name.to_str().and_then(|s| s.parse::<u32>().ok()) else {
            continue;
        };
        if pid == my_pid {
            continue;
        }
        let Ok(raw) = std::fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        let Some(first_arg) = raw.split(|&b| b == 0).next() else {
            continue;
        };
        let exe = String::from_utf8_lossy(first_arg).to_ascii_lowercase();
        if exe.split(['/', char::from(92u8)]).next_back() == Some("vodka.exe") {
            return true;
        }
    }
    false
}

pub fn is_launch_active() -> bool {
    LAUNCH_ACTIVE.load(std::sync::atomic::Ordering::Acquire)
}

pub fn is_game_busy() -> bool {
    is_launch_active() || is_vodka_running()
}

pub fn try_acquire_launch() -> bool {
    if is_vodka_running() {
        return false;
    }
    LAUNCH_ACTIVE
        .compare_exchange(
            false,
            true,
            std::sync::atomic::Ordering::AcqRel,
            std::sync::atomic::Ordering::Acquire,
        )
        .is_ok()
}

pub fn release_launch() {
    LAUNCH_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
}

fn spawn_proton_child(cfg: &LauncherConfig, prepare_only: bool) -> Result<(std::process::Child, String), String> {
    let spec = build_launch_spec(cfg, prepare_only)?;

    for sub in ["compatdata", "data", "cache", "logs"] {
        std::fs::create_dir_all(Path::new(&cfg.vodka_dir).join(sub)).map_err(|e| e.to_string())?;
    }

    let mut cmd = Command::new(&spec.program);
    cmd.current_dir(&spec.cwd)
        .args(&spec.args)
        .envs(&spec.env)
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    let child = cmd.spawn().map_err(|e| format!("Error al lanzar Proton: {e}"))?;
    let msg = if prepare_only {
        "Compilando shaders en segundo plano...".into()
    } else {
        "Vodka iniciado con Proton.".into()
    };
    Ok((child, msg))
}

pub fn launch_vodka(cfg: &LauncherConfig, prepare_only: bool) -> Result<String, String> {
    if !try_acquire_launch() {
        return Err("Vodka ya está en ejecución.".into());
    }
    match spawn_proton_child(cfg, prepare_only) {
        Ok((mut child, msg)) => {
            std::thread::spawn(move || {
                let _ = child.wait();
                while is_vodka_running() {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                release_launch();
            });
            Ok(msg)
        }
        Err(e) => {
            release_launch();
            Err(e)
        }
    }
}

pub fn launch_vodka_async<F>(cfg: LauncherConfig, prepare_only: bool, on_event: F) -> bool
where
    F: Fn(Result<String, String>, bool) + Send + 'static,
{
    if !try_acquire_launch() {
        return false;
    }
    std::thread::spawn(move || {
        let _ = cfg.save();
        match spawn_proton_child(&cfg, prepare_only) {
            Ok((mut child, msg)) => {
                on_event(Ok(msg), true);
                let _ = child.wait();
                while is_vodka_running() {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
                release_launch();
                on_event(Ok("__DONE__".into()), false);
            }
            Err(e) => {
                release_launch();
                on_event(Err(e), false);
            }
        }
    });
    true
}
