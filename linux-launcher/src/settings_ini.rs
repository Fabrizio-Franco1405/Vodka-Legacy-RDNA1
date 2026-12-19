use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Mapeo bidireccional entre claves de F10 (settings.ini) y variables LARP_*
pub const F10_ENV_MAP: &[(&str, &str)] = &[
    ("resolution", "LARP_RESOLUTION"),
    ("frame_rate", "LARP_FRAME_RATE"),
    ("upscaler", "LARP_UPSCALER"),
    ("upscaler_mode", "LARP_UPSCALER_SCALE"),
    ("upscaler_sharpening", "LARP_SHARPENING"),
    ("hud_placement", "LARP_HUD_PLACEMENT"),
    ("hud_scale", "LARP_HUD_SCALE"),
    ("exposure", "LARP_EXPOSURE"),
    ("hdr", "LARP_HDR"),
    ("hdr_paper_white", "LARP_HDR_PAPER_WHITE"),
    ("hdr_peak_nits", "LARP_HDR_MAX_NITS"),
    ("frame_generation", "LARP_FRAME_GENERATION"),
    ("frame_generator", "LARP_FRAME_GENERATOR"),
    ("reflex", "LARP_REFLEX"),
    ("texture_detail", "LARP_TEXTURE_DETAIL"),
    ("first_person", "LARP_FIRST_PERSON"),
    ("weather_fix", "LARP_WEATHER_FIX"),
    ("display_mode", "LARP_DISPLAY_MODE"),
    ("stretch", "LARP_STRETCH"),
    ("perf_overlay", "LARP_PERF_OVERLAY"),
    ("prompts", "LARP_PROMPTS"),
    ("controls", "LARP_CONTROLS"),
    ("motion_blur", "LARP_MOTION_BLUR"),
    ("traffic_density", "LARP_TRAFFIC_DENSITY"),
];

pub fn settings_ini_path(vodka_dir: &str) -> PathBuf {
    Path::new(vodka_dir).join("data").join("7952987A").join("settings.ini")
}

/// Lee settings.ini (F10) e importa sus valores hacia env_overrides del Launcher
pub fn import_from_ini(ini_path: &Path, env_overrides: &mut BTreeMap<String, String>) -> Result<usize, String> {
    if !ini_path.is_file() {
        return Ok(0);
    }
    let raw = std::fs::read_to_string(ini_path).map_err(|e| e.to_string())?;
    let mut imported = 0;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("#") || trimmed.starts_with(";") || trimmed.starts_with("[") {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once("=") {
            let key = k.trim();
            let val = v.trim();
            if let Some((_, env_key)) = F10_ENV_MAP.iter().find(|(ini_k, _)| *ini_k == key) {
                if !val.is_empty() && !val.eq_ignore_ascii_case("default") {
                    env_overrides.insert((*env_key).to_string(), val.to_string());
                    imported += 1;
                }
            }
        }
    }
    Ok(imported)
}

/// Exporta las opciones del Launcher hacia settings.ini (F10) preservando otras claves existentes
pub fn export_to_ini(ini_path: &Path, env_overrides: &BTreeMap<String, String>) -> Result<usize, String> {
    if let Some(parent) = ini_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut existing = BTreeMap::new();
    if let Ok(raw) = std::fs::read_to_string(ini_path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("#") || trimmed.starts_with(";") || trimmed.starts_with("[") {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once("=") {
                existing.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }

    let mut written = 0;
    for (ini_k, env_k) in F10_ENV_MAP {
        if let Some(val) = env_overrides.get(*env_k) {
            if !val.trim().is_empty() {
                existing.insert((*ini_k).to_string(), val.trim().to_string());
                written += 1;
            }
        }
    }

    let mut out = String::from("[layer]
");
    for (k, v) in existing {
        out.push_str(&format!("{k} = {v}
"));
    }
    std::fs::write(ini_path, out).map_err(|e| e.to_string())?;
    Ok(written)
}

/// Devuelve la fecha de modificación actual de settings.ini para detectar cambios externos (F10).
pub fn ini_mtime(ini_path: &Path) -> Option<std::time::SystemTime> {
    std::fs::metadata(ini_path).ok()?.modified().ok()
}

/// Lee el contenido crudo de settings.ini para el visor de solo lectura en el launcher.
pub fn read_raw_ini(ini_path: &Path) -> String {
    match std::fs::read_to_string(ini_path) {
        Ok(s) if !s.trim().is_empty() => s,
        Ok(_) => "(settings.ini está vacío)".to_string(),
        Err(_) => "(settings.ini aún no existe)".to_string(),
    }
}
