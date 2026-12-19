use std::fs;
use vodka_linux_launcher::config::LauncherConfig;

fn temp_cfg_path(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("vodka_cfg_{}_{}.json", name, std::process::id()));
    let _ = fs::remove_file(&p);
    p
}

#[test]
fn config_empty_file_returns_err() {
    let p = temp_cfg_path("empty");
    fs::write(&p, "").unwrap();
    assert!(LauncherConfig::load_from(&p).is_err(), "Un archivo vacío debe devolver Err");
    let _ = fs::remove_file(&p);
}

#[test]
fn config_garbage_text_returns_err() {
    let p = temp_cfg_path("garbage");
    fs::write(&p, "kafsdgsadjfjk{{{not_json").unwrap();
    assert!(LauncherConfig::load_from(&p).is_err(), "Texto basura debe devolver Err");
    let _ = fs::remove_file(&p);
}

#[test]
fn config_truncated_json_returns_err() {
    let p = temp_cfg_path("truncated");
    fs::write(&p, r#"{"vodka_dir": "/tmp/a", "resolution":"#).unwrap();
    assert!(LauncherConfig::load_from(&p).is_err(), "JSON truncado debe devolver Err");
    let _ = fs::remove_file(&p);
}

#[test]
fn config_missing_new_playtime_fields_uses_serde_default() {
    let p = temp_cfg_path("legacy");
    let legacy = serde_json::json!({
        "vodka_dir": "/tmp/vodka",
        "game_dir": "/tmp/game",
        "proton_bin": "/tmp/proton",
        "steam_root": "/tmp/steam",
        "console_profile": "series-s",
        "display_mode": "borderless",
        "resolution": "1920x1080",
        "shadow_mode": "0",
        "stream_budget_mb": 0,
        "lazy_pipelines": false,
        "no_hold": false,
        "env_overrides": {}
    });
    fs::write(&p, legacy.to_string()).unwrap();
    let cfg = LauncherConfig::load_from(&p).expect("Config legado válido debe cargar con defaults");
    assert_eq!(cfg.vodka_dir, "/tmp/vodka");
    assert_eq!(cfg.total_playtime_secs, 0);
    assert!(cfg.last_played_epoch.is_none());
    let _ = fs::remove_file(&p);
}

#[test]
fn config_roundtrip_preserves_playtime_and_overrides() {
    let p = temp_cfg_path("roundtrip");
    let mut cfg = LauncherConfig {
        total_playtime_secs: 12345,
        last_played_epoch: Some(1797652143),
        ..Default::default()
    };
    cfg.env_overrides.insert("VODKA_DISCORD_RPC".into(), "0".into());
    cfg.save_to(&p).unwrap();

    let loaded = LauncherConfig::load_from(&p).expect("El roundtrip debe deserializar sin error");
    assert_eq!(loaded.total_playtime_secs, 12345);
    assert_eq!(loaded.last_played_epoch, Some(1797652143));
    assert_eq!(loaded.env_overrides.get("VODKA_DISCORD_RPC").map(String::as_str), Some("0"));
    let _ = fs::remove_file(&p);
}

#[test]
fn config_extreme_playtime_u64_max_persists() {
    let p = temp_cfg_path("max");
    let cfg = LauncherConfig {
        total_playtime_secs: u64::MAX,
        ..Default::default()
    };
    cfg.save_to(&p).unwrap();
    let loaded = LauncherConfig::load_from(&p).expect("u64::MAX debe persistir correctamente");
    assert_eq!(loaded.total_playtime_secs, u64::MAX);
    let _ = fs::remove_file(&p);
}
