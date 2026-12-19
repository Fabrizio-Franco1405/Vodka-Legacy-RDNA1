use std::collections::BTreeMap;
use std::fs;
use vodka_linux_launcher::settings_ini::{export_to_ini, import_from_ini, ini_mtime, read_raw_ini};

fn temp_ini(name: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join(format!("vodka_ini_{}_{}.ini", name, std::process::id()));
    let _ = fs::remove_file(&p);
    p
}

#[test]
fn ini_missing_file_imports_zero_and_mtime_is_none() {
    let p = temp_ini("missing");
    let mut ov = BTreeMap::new();
    assert_eq!(import_from_ini(&p, &mut ov).unwrap(), 0);
    assert!(ini_mtime(&p).is_none());
    assert!(read_raw_ini(&p).contains("no existe"));
}

#[test]
fn ini_empty_file_imports_zero_without_error() {
    let p = temp_ini("empty");
    fs::write(&p, "").unwrap();
    let mut ov = BTreeMap::new();
    assert_eq!(import_from_ini(&p, &mut ov).unwrap(), 0);
    assert!(read_raw_ini(&p).contains("vacío"));
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_garbage_and_corrupt_lines_are_ignored_safely() {
    let p = temp_ini("garbage");
    fs::write(&p, "kafsdgsadjfjk
=====
# comentario
[layer]
upscaler_mode = quality
").unwrap();
    let mut ov = BTreeMap::new();
    assert_eq!(import_from_ini(&p, &mut ov).unwrap(), 1);
    assert_eq!(ov.get("LARP_UPSCALER_SCALE").map(String::as_str), Some("quality"));
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_default_values_are_not_imported_as_overrides() {
    let p = temp_ini("default_val");
    fs::write(&p, "[layer]
first_person = default
texture_detail = 2
").unwrap();
    let mut ov = BTreeMap::new();
    assert_eq!(import_from_ini(&p, &mut ov).unwrap(), 1);
    assert!(!ov.contains_key("LARP_FIRST_PERSON"));
    assert_eq!(ov.get("LARP_TEXTURE_DETAIL").map(String::as_str), Some("2"));
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_export_preserves_unknown_game_keys() {
    let p = temp_ini("preserve");
    fs::write(&p, "[layer]
custom_secret_key = 999
texture_detail = 1
").unwrap();
    let mut ov = BTreeMap::new();
    ov.insert("LARP_TEXTURE_DETAIL".into(), "2".into());
    export_to_ini(&p, &ov).unwrap();
    let raw = fs::read_to_string(&p).unwrap();
    assert!(raw.contains("custom_secret_key = 999"));
    assert!(raw.contains("texture_detail = 2"));
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_bidirectional_roundtrip_f10_and_launcher() {
    let p = temp_ini("roundtrip");
    let mut ov1 = BTreeMap::new();
    ov1.insert("LARP_UPSCALER".into(), "fsr".into());
    ov1.insert("LARP_FRAME_GENERATION".into(), "off".into());
    ov1.insert("LARP_TRAFFIC_DENSITY".into(), "50%".into());
    export_to_ini(&p, &ov1).unwrap();

    let mut ov2 = BTreeMap::new();
    assert_eq!(import_from_ini(&p, &mut ov2).unwrap(), 3);
    assert_eq!(ov1, ov2);
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_external_edit_updates_mtime() {
    let p = temp_ini("mtime");
    fs::write(&p, "[layer]
frame_rate = 30
").unwrap();
    let t1 = ini_mtime(&p).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    fs::write(&p, "[layer]
frame_rate = 60
").unwrap();
    let t2 = ini_mtime(&p).unwrap();
    assert!(t2 >= t1);
    let _ = fs::remove_file(&p);
}

#[test]
fn ini_empty_override_value_is_not_written() {
    let p = temp_ini("empty_override");
    let mut ov = BTreeMap::new();
    ov.insert("LARP_FRAME_RATE".into(), "   ".into());
    assert_eq!(export_to_ini(&p, &ov).unwrap(), 0);
    let raw = fs::read_to_string(&p).unwrap();
    assert!(!raw.contains("frame_rate"));
    let _ = fs::remove_file(&p);
}
