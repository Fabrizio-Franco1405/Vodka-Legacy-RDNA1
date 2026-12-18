use std::fs;
use std::path::PathBuf;
use vodka_linux_launcher::config::LauncherConfig;
use vodka_linux_launcher::i18n::Locale;
use vodka_linux_launcher::proton::{build_launch_spec, to_win_path, validate_paths};
use vodka_linux_launcher::schema::{Control, SETTINGS};
use vodka_linux_launcher::settings_ini::{export_to_ini, import_from_ini, settings_ini_path, F10_ENV_MAP};
use vodka_linux_launcher::theme::Theme;

fn make_sandbox(name: &str) -> (PathBuf, LauncherConfig) {
    let root = std::env::temp_dir().join(format!("vodka_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let vodka_dir = root.join("vodka");
    let game_dir = root.join("game");
    let fsr_dir = vodka_dir.join("fsr");
    let shader_dir = vodka_dir.join("shader-replace");
    fs::create_dir_all(&fsr_dir).unwrap();
    fs::create_dir_all(&shader_dir).unwrap();
    fs::create_dir_all(&game_dir).unwrap();

    fs::write(vodka_dir.join("vodka.exe"), b"MZ").unwrap();
    fs::write(game_dir.join("game_scarlett_master.exe"), b"MZ").unwrap();
    let proton_bin = root.join("proton");
    fs::write(&proton_bin, b"#!/bin/sh").unwrap();

    let cfg = LauncherConfig {
        vodka_dir: vodka_dir.to_string_lossy().into_owned(),
        game_dir: game_dir.to_string_lossy().into_owned(),
        proton_bin: proton_bin.to_string_lossy().into_owned(),
        steam_root: root.join("steam").to_string_lossy().into_owned(),
        ..Default::default()
    };
    (root, cfg)
}

#[test]
fn test_every_single_setting_propagates_to_launch_spec() {
    let (root, mut cfg) = make_sandbox("all_settings");

    for def in SETTINGS {
        let test_val = match def.control {
            Control::Toggle => if def.default_val == "1" { "0" } else { "1" },
            Control::Segmented(opts) | Control::Dropdown(opts) => {
                opts.iter().copied().find(|o| !o.is_empty() && *o != def.default_val).unwrap_or("1")
            }
            Control::Text(_) => "42",
        };
        cfg.env_overrides.insert(def.env_key.into(), test_val.into());
    }

    let spec = build_launch_spec(&cfg, false).expect("build_launch_spec debe pasar con sandbox valido");
    for def in SETTINGS {
        let expected = cfg.env_overrides.get(def.env_key).unwrap();
        assert_eq!(
            spec.env.get(def.env_key),
            Some(expected),
            "La opcion {} ({}) no se propago al entorno de Proton",
            def.title,
            def.env_key
        );
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_fsr_resolutions_and_prompts_xbox_ps_keys() {
    let (root, mut cfg) = make_sandbox("fsr_res_prompts");

    // FSR + Frame Gen + Resolution
    cfg.env_overrides.insert("LARP_UPSCALER".into(), "fsr".into());
    cfg.env_overrides.insert("LARP_UPSCALER_SCALE".into(), "balanced".into());
    cfg.env_overrides.insert("LARP_FRAME_GENERATION".into(), "2x".into());
    cfg.env_overrides.insert("LARP_RESOLUTION".into(), "2560x1440".into());

    for prompt in ["xbox", "playstation", "keys", "auto"] {
        cfg.env_overrides.insert("LARP_PROMPTS".into(), prompt.into());
        let spec = build_launch_spec(&cfg, false).unwrap();
        assert_eq!(spec.env.get("LARP_PROMPTS").map(String::as_str), Some(prompt));
        assert_eq!(spec.env.get("LARP_UPSCALER").map(String::as_str), Some("fsr"));
        assert_eq!(spec.env.get("LARP_UPSCALER_SCALE").map(String::as_str), Some("balanced"));
        assert_eq!(spec.env.get("LARP_RESOLUTION").map(String::as_str), Some("2560x1440"));
        assert!(spec.env.contains_key("LARP_FSR_PATH"));
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_console_profiles_series_s_and_series_x_and_prepare_shaders() {
    let (root, mut cfg) = make_sandbox("profiles");

    for profile in ["series-s", "series-x"] {
        cfg.console_profile = profile.into();
        cfg.stream_budget_mb = 3000;
        let spec = build_launch_spec(&cfg, false).unwrap();
        assert!(spec.args.windows(2).any(|w| w == ["--console", profile]));
        assert!(spec.args.windows(2).any(|w| w == ["--stream-budget", "3000"]));
    }

    let prep = build_launch_spec(&cfg, true).unwrap();
    assert!(prep.args.contains(&"prepare-shaders".to_string()));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_error_handling_for_invalid_paths_and_profiles() {
    let (root, mut cfg) = make_sandbox("errors");

    let mut bad_vodka = cfg.clone();
    bad_vodka.vodka_dir = root.join("no_existe").to_string_lossy().into_owned();
    assert!(validate_paths(&bad_vodka).is_err());

    let mut bad_game = cfg.clone();
    bad_game.game_dir = root.join("no_existe").to_string_lossy().into_owned();
    assert!(validate_paths(&bad_game).is_err());

    let mut bad_proton = cfg.clone();
    bad_proton.proton_bin = root.join("no_proton").to_string_lossy().into_owned();
    assert!(validate_paths(&bad_proton).is_err());

    cfg.console_profile = "ps5".into();
    assert!(validate_paths(&cfg).is_err());

    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_locales_switch_from_json_files() {
    let es = Locale::load("es");
    let en = Locale::load("en");
    assert_eq!(es.tag, "es");
    assert_eq!(en.tag, "en");
    assert_ne!(es.get("menu.title", "Settings"), en.get("menu.title", "Settings"));
    assert_eq!(es.get("menu.title", ""), "Ajustes");
}

#[test]
fn test_persistence_and_themes_across_reopen() {
    let (root, mut cfg) = make_sandbox("persistence");
    let cfg_file = root.join("config.json");

    cfg.theme = Theme::Obsidian;
    cfg.console_profile = "series-x".into();
    cfg.lazy_pipelines = true;
    cfg.env_overrides.insert("LARP_D3D12_DRED".into(), "1".into());
    cfg.env_overrides.insert("LARP_LANGUAGE".into(), "es".into());
    cfg.save_to(&cfg_file).unwrap();

    let reloaded = LauncherConfig::load_from(&cfg_file).unwrap();
    assert_eq!(reloaded, cfg);
    assert_eq!(reloaded.theme, Theme::Obsidian);
    assert_eq!(reloaded.env_overrides.get("LARP_D3D12_DRED").map(String::as_str), Some("1"));

    for t in Theme::ALL {
        assert!(!t.name().is_empty());
        let _ = t.palette();
    }
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_bidirectional_f10_settings_ini_sync() {
    let (root, mut cfg) = make_sandbox("f10_sync");
    let ini = settings_ini_path(&cfg.vodka_dir);

    // 1) Launcher -> F10 (settings.ini)
    cfg.env_overrides.insert("LARP_RESOLUTION".into(), "1920x1080".into());
    cfg.env_overrides.insert("LARP_UPSCALER".into(), "fsr".into());
    cfg.env_overrides.insert("LARP_TEXTURE_DETAIL".into(), "1".into());
    let written = export_to_ini(&ini, &cfg.env_overrides).unwrap();
    assert!(written >= 3);
    assert!(ini.is_file());

    // 2) Cambio hecho dentro del juego con F10 -> Launcher lo importa al abrir
    let raw = fs::read_to_string(&ini).unwrap().replace("texture_detail = 1", "texture_detail = 2");
    fs::write(&ini, format!("{raw}first_person = 1
")).unwrap();

    let mut fresh_env = std::collections::BTreeMap::new();
    let imported = import_from_ini(&ini, &mut fresh_env).unwrap();
    assert!(imported >= 4);
    assert_eq!(fresh_env.get("LARP_TEXTURE_DETAIL").map(String::as_str), Some("2"));
    assert_eq!(fresh_env.get("LARP_FIRST_PERSON").map(String::as_str), Some("1"));
    assert!(!fresh_env.contains_key("LARP_FRAME_GENERATION"), "No se debe importar el literal default");
    assert!(!F10_ENV_MAP.is_empty());

    assert_eq!(to_win_path("/run/media/test"), "Z:\\run\\media\\test");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn test_theme_palettes_and_launcher_locales() {
    assert_eq!(Theme::ALL.len(), 8);

    let mut names = std::collections::HashSet::new();
    let mut accents = std::collections::HashSet::new();
    let mut dark_count = 0;
    let mut light_count = 0;

    for t in Theme::ALL {
        assert!(names.insert(t.name()), "Nombre de tema duplicado: {}", t.name());
        let p = t.palette();
        assert!(accents.insert(p.accent), "Color de acento duplicado en {}", t.name());
        assert_ne!(p.bg, p.text, "Sin contraste en {}", t.name());
        if p.is_dark { dark_count += 1; } else { light_count += 1; }

        let json = serde_json::to_string(&t).unwrap();
        let back: Theme = serde_json::from_str(&json).unwrap();
        assert_eq!(back, t);
    }

    assert_eq!(dark_count, 6);
    assert_eq!(light_count, 2);

    let es = Locale::load("es");
    let en = Locale::load("en");
    assert_eq!(es.get("launcher.color_theme", ""), "Tema de color");
    assert_eq!(en.get("launcher.color_theme", ""), "Color Theme");
}

#[test]
fn test_100_percent_settings_have_exact_translations() {
    let es = Locale::load("es");
    let en = Locale::load("en");

    for def in SETTINGS {
        assert!(!def.label_key.is_empty(), "Falta label_key en {}", def.env_key);
        assert!(!def.about_key.is_empty(), "Falta about_key en {}", def.env_key);
        assert!(en.has_key(def.label_key), "Falta clave EN: {}", def.label_key);
        assert!(en.has_key(def.about_key), "Falta clave EN: {}", def.about_key);
        assert!(es.has_key(def.label_key), "Falta clave ES: {}", def.label_key);
        assert!(es.has_key(def.about_key), "Falta clave ES: {}", def.about_key);
        assert_ne!(
            es.get(def.about_key, ""),
            en.get(def.about_key, ""),
            "La descripcion ES de {} sigue en ingles",
            def.env_key
        );
    }
}

#[test]
fn test_single_instance_launch_lock_prevents_duplicates() {
    use vodka_linux_launcher::proton;
    proton::release_launch();
    assert!(proton::try_acquire_launch(), "El primer clic debe adquirir el candado");
    for _ in 0..100 {
        assert!(!proton::try_acquire_launch(), "Clics repetidos no deben lanzar duplicados");
    }
    assert!(proton::is_launch_active());
    proton::release_launch();
    assert!(!proton::is_launch_active());
}
