use std::fs;
use vodka_linux_launcher::runtimes::{install_runtime, is_installed, RUNTIMES};

fn temp_dir(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("vodka_test_rt_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn runtimes_non_existent_dir_returns_false() {
    for rt in RUNTIMES {
        assert!(!is_installed("/ruta/imposible/kafsdgsadjfjk", rt));
    }
}

#[test]
fn runtimes_empty_dir_returns_false() {
    let d = temp_dir("empty");
    for rt in RUNTIMES {
        assert!(!is_installed(d.to_str().unwrap(), rt));
    }
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn runtimes_detects_fsr_loader_and_upscaler_dlls() {
    let d = temp_dir("fsr");
    fs::create_dir_all(d.join("fsr")).unwrap();
    fs::write(d.join("fsr/amd_fidelityfx_loader_dx12.dll"), b"dll").unwrap();
    let fsr = RUNTIMES.iter().find(|r| r.id == "fsr").unwrap();
    assert!(is_installed(d.to_str().unwrap(), fsr));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn runtimes_detects_case_insensitive_paths() {
    let d = temp_dir("case");
    fs::create_dir_all(d.join("DLSS")).unwrap();
    fs::write(d.join("DLSS/NVNGX_DLSS.DLL"), b"dll").unwrap();
    let dlss = RUNTIMES.iter().find(|r| r.id == "dlss").unwrap();
    assert!(is_installed(d.to_str().unwrap(), dlss));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn runtimes_garbage_files_do_not_trigger_false_positive() {
    let d = temp_dir("garbage");
    fs::write(d.join("kafsdgsadjfjk.dll"), b"junk").unwrap();
    for rt in RUNTIMES {
        assert!(!is_installed(d.to_str().unwrap(), rt));
    }
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn runtimes_install_rejects_invalid_directory() {
    let sdl = RUNTIMES[0];
    let res = install_runtime("/ruta/inexistente/kafsdgsadjfjk", sdl);
    assert!(res.is_err());
}

#[test]
fn runtimes_all_have_https_urls_and_i18n_keys() {
    for rt in RUNTIMES {
        assert!(rt.url.starts_with("https://"), "URL insegura en {}", rt.id);
        assert!(rt.desc_key.starts_with("runtimes."));
    }
}

#[test]
fn runtimes_deleting_dll_reverts_to_not_installed() {
    let d = temp_dir("delete_flip");
    let dll = d.join("SDL3.dll");
    fs::write(&dll, b"dll").unwrap();
    let sdl = RUNTIMES.iter().find(|r| r.id == "sdl3").unwrap();
    assert!(is_installed(d.to_str().unwrap(), sdl));
    fs::remove_file(&dll).unwrap();
    assert!(!is_installed(d.to_str().unwrap(), sdl), "Al borrar el DLL debe volver a pedir instalar");
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn runtimes_direct_install_paths_match_check_files() {
    use vodka_linux_launcher::runtimes::InstallKind;
    for rt in RUNTIMES {
        if let InstallKind::DirectFile(rel) = rt.kind {
            assert!(
                rt.check_files.contains(&rel),
                "La ruta de instalación {} de {} no coincide con check_files",
                rel,
                rt.id
            );
        }
    }
}
