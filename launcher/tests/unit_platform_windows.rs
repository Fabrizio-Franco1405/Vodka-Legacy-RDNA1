use std::fs;
use vodka_launcher::config::LauncherConfig;
use vodka_launcher::platform::windows::{build_launch_spec, validate_paths, BADGE_LABEL, WINDOW_TITLE};

#[test]
fn windows_labels_are_distinct_from_linux() {
    assert_eq!(BADGE_LABEL, "WINDOWS NATIVE");
    assert_eq!(WINDOW_TITLE, "VODKA Windows Launcher");
}

#[test]
fn windows_validate_paths_rejects_missing_executables() {
    let cfg = LauncherConfig::default();
    assert!(validate_paths(&cfg).is_err());
}

#[test]
fn windows_build_launch_spec_runs_vodka_exe_directly_without_proton() {
    let dir = std::env::temp_dir().join(format!("vodka_win_test_{}", std::process::id()));
    let vodka_dir = dir.join("vodka");
    let game_dir = dir.join("game");
    fs::create_dir_all(&vodka_dir).unwrap();
    fs::create_dir_all(&game_dir).unwrap();
    fs::write(vodka_dir.join("vodka.exe"), b"MZ").unwrap();
    fs::write(game_dir.join("game_scarlett_master.exe"), b"MZ").unwrap();

    let mut cfg = LauncherConfig {
        vodka_dir: vodka_dir.to_string_lossy().to_string(),
        game_dir: game_dir.to_string_lossy().to_string(),
        console_profile: "series-x".into(),
        ..Default::default()
    };
    cfg.env_overrides.insert("LARP_UPSCALER".into(), "fsr".into());

    let spec = build_launch_spec(&cfg, false).expect("valid windows launch spec");
    assert!(spec.program.ends_with("vodka.exe"));
    assert_eq!(spec.cwd, cfg.vodka_dir);
    assert!(spec.args.contains(&"--console".to_string()));
    assert!(spec.args.contains(&"series-x".to_string()));
    assert!(spec.args.last().unwrap().ends_with("game_scarlett_master.exe"));
    assert!(!spec.args.last().unwrap().starts_with("Z:"));
    assert_eq!(spec.env.get("LARP_UPSCALER").map(String::as_str), Some("fsr"));

    let prep = build_launch_spec(&cfg, true).expect("valid prepare spec");
    assert!(prep.args.contains(&"--prepare-shaders".to_string()));

    let _ = fs::remove_dir_all(&dir);
}
