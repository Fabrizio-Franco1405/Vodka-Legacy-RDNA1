use std::path::Path;
use vodka_launcher::i18n::Locale;
use vodka_launcher::runtimes::RUNTIMES;
use vodka_launcher::schema::SETTINGS;

#[test]
fn i18n_garbage_language_code_never_panics() {
    let loc = Locale::load("kafsdgsadjfjk_999");
    assert!(!loc.has_key("clave.inexistente"));
    assert_eq!(loc.get("clave.inexistente", "Fallback"), "Fallback");
}

#[test]
fn i18n_empty_language_code_falls_back_safely() {
    let loc = Locale::load("");
    assert_eq!(loc.get("clave.inexistente", "Default"), "Default");
}

#[test]
fn i18n_en_and_es_cover_100_percent_of_settings_without_fallback() {
    for lang in ["en", "es", "fr", "de", "it", "pt-BR", "ru"] {
        let loc = Locale::load(lang);
        for def in SETTINGS {
            assert!(loc.has_key(def.label_key), "Falta clave real {} en {}", def.label_key, lang);
            assert!(loc.has_key(def.about_key), "Falta clave real {} en {}", def.about_key, lang);
            assert!(!loc.get(def.label_key, "").trim().is_empty());
            assert!(!loc.get(def.about_key, "").trim().is_empty());
        }
    }
}

#[test]
fn i18n_all_runtimes_have_real_keys_without_english_fallback() {
    let en = Locale::load("en");
    for lang in ["en", "es", "fr", "ru"] {
        let loc = Locale::load(lang);
        for k in ["runtimes.title", "runtimes.verified", "runtimes.install"] {
            assert!(loc.has_key(k), "Falta clave real {k} en {lang}.json");
        }
        for rt in RUNTIMES {
            assert!(loc.has_key(rt.desc_key), "Falta clave real {} en {lang}.json", rt.desc_key);
            if lang != "en" {
                assert_ne!(
                    loc.get(rt.desc_key, ""),
                    en.get(rt.desc_key, ""),
                    "{} en {lang}.json sigue igual que en inglés",
                    rt.desc_key
                );
            }
        }
    }
}

#[test]
fn i18n_russian_locale_has_real_ui_translations_and_language_lifeline() {
    let en = Locale::load("en");
    let ru = Locale::load("ru");
    let lbl = ru.get("setting.language.label", "");
    assert!(ru.has_key("setting.language.label"));
    assert!(lbl.contains("Language"), "ru.json debe incluir / Language");

    for k in [
        "launcher.play",
        "launcher.settings",
        "launcher.saves",
        "launcher.system",
        "launcher.logs",
        "launcher.vodka_folder",
        "launcher.game_folder",
        "launcher.proton_bin",
    ] {
        assert!(ru.has_key(k), "Falta clave real {k} en ru.json");
        assert_ne!(ru.get(k, ""), en.get(k, ""), "{k} en ru.json no está traducido");
    }
}

#[test]
fn i18n_play_tab_keys_exist_real_in_all_supported_json_files() {
    let required = [
        "launcher.vodka_folder",
        "launcher.game_folder",
        "launcher.proton_bin",
        "launcher.lazy_pipelines",
        "launcher.no_hold",
    ];
    for lang in ["en", "es", "fr", "de", "it", "pt-BR", "ru"] {
        assert!(Path::new(&format!("locales/{lang}.json")).is_file(), "Falta locales/{lang}.json");
        let loc = Locale::load(lang);
        for k in required {
            assert!(loc.has_key(k), "Falta clave real {k} en {lang}.json");
        }
    }
}

#[test]
fn i18n_all_locales_match_en_json_keys_1_to_1() {
    let en_raw = std::fs::read_to_string("locales/en.json").unwrap();
    let en_val: serde_json::Value = serde_json::from_str(&en_raw).unwrap();
    let en_keys: Vec<&str> = en_val["messages"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();

    for lang in ["es", "fr", "de", "it", "pt-BR", "ru"] {
        let raw = std::fs::read_to_string(format!("locales/{lang}.json")).unwrap();
        let val: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let msgs = val["messages"].as_object().unwrap();
        for k in &en_keys {
            assert!(
                msgs.contains_key(*k),
                "Paridad rota: falta la clave {k} de en.json en {lang}.json"
            );
        }
    }
}

#[test]
fn i18n_strict_1_to_1_line_and_sidebar_parity() {
    let en_raw = std::fs::read_to_string("locales/en.json").unwrap();
    let en_val: serde_json::Value = serde_json::from_str(&en_raw).unwrap();
    let en_msgs = en_val["messages"].as_object().unwrap();
    let en_lines = en_raw.lines().count();

    for entry in std::fs::read_dir("locales").unwrap().flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
        let raw = std::fs::read_to_string(&path).unwrap();
        let val: serde_json::Value = serde_json::from_str(&raw).unwrap();
        let msgs = val["messages"].as_object().unwrap();

        assert_eq!(msgs.len(), en_msgs.len(), "{stem}.json key count mismatch");
        assert_eq!(raw.lines().count(), en_lines, "{stem}.json line count mismatch");

        if stem != "en" {
            let keys: &[&str] = if stem == "de" {
                &["launcher.saves", "launcher.logs"]
            } else {
                &["launcher.saves", "launcher.logs", "launcher.system"]
            };
            for &key in keys {
                let v = msgs.get(key).and_then(|x| x.as_str()).unwrap_or("");
                let en_v = en_msgs.get(key).and_then(|x| x.as_str()).unwrap_or("");
                assert_ne!(v, en_v, "{stem}.json left {key} untranslated ({v})");
            }
        }
    }
}
