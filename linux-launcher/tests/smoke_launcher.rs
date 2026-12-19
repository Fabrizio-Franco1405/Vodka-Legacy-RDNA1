use std::collections::HashSet;
use vodka_linux_launcher::schema::{Section, SETTINGS};
use vodka_linux_launcher::theme::Theme;

#[test]
fn smoke_settings_not_empty() {
    assert!(SETTINGS.len() >= 20, "SETTINGS debe tener las opciones del launcher");
}

#[test]
fn smoke_no_duplicate_env_keys() {
    let mut seen = HashSet::new();
    for def in SETTINGS {
        assert!(seen.insert(def.env_key), "env_key duplicada en schema.rs: {}", def.env_key);
    }
}

#[test]
fn smoke_every_setting_has_non_empty_metadata() {
    for def in SETTINGS {
        assert!(!def.env_key.trim().is_empty());
        assert!(!def.label_key.trim().is_empty());
        assert!(!def.about_key.trim().is_empty());
        assert!(!def.title.trim().is_empty());
        assert!(!def.desc.trim().is_empty());
    }
}

#[test]
fn smoke_all_sections_have_locale_keys() {
    for sec in Section::ALL {
        assert!(!sec.locale_key().is_empty());
        assert!(!sec.fallback_label().is_empty());
    }
}

#[test]
fn smoke_discord_rpc_setting_exists_with_default_on() {
    let def = SETTINGS.iter().find(|s| s.env_key == "VODKA_DISCORD_RPC").expect("Falta VODKA_DISCORD_RPC");
    assert_eq!(def.default_val, "1");
    assert_eq!(def.section, Section::GameLauncher);
}

#[test]
fn smoke_all_themes_produce_valid_palettes() {
    for theme in Theme::ALL {
        let pal = theme.palette();
        assert_ne!(pal.bg, pal.text, "El fondo y texto no pueden ser iguales en {:?}", theme);
    }
}
