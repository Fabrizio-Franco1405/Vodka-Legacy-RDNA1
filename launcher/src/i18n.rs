use std::collections::HashMap;
use std::path::PathBuf;

pub struct Locale {
    pub tag: String,
    messages: HashMap<String, String>,
    fallback_en: HashMap<String, String>,
}

fn load_into(map: &mut HashMap<String, String>, candidates: &[PathBuf]) {
    for path in candidates {
        if let Ok(raw) = std::fs::read_to_string(path) {
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(obj) = val.get("messages").and_then(|m| m.as_object()) {
                    for (k, v) in obj {
                        if let Some(s) = v.as_str() {
                            map.insert(k.clone(), s.to_string());
                        }
                    }
                }
            }
            break;
        }
    }
}

fn load_merged_map(tag: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()));

    let mut launcher_paths = vec![
        PathBuf::from(format!("launcher/locales/{tag}.json")),
        PathBuf::from(format!("locales/{tag}.json")),
    ];

    if let Some(dir) = exe_dir {
        launcher_paths.insert(0, dir.join(format!("locales/{tag}.json")));
    }

    load_into(&mut map, &launcher_paths);
    map
}

impl Locale {
    pub fn load(tag: &str) -> Self {
        let resolved = if tag.is_empty() || tag == "auto" {
            let lang = std::env::var("LANG").unwrap_or_else(|_| "en".into());
            if lang.starts_with("es") { "es" }
            else if lang.starts_with("pt") { "pt-BR" }
            else if lang.starts_with("fr") { "fr" }
            else if lang.starts_with("de") { "de" }
            else if lang.starts_with("it") { "it" }
            else if lang.starts_with("pl") { "pl" }
            else if lang.starts_with("ru") { "ru" }
            else if lang.starts_with("tr") { "tr" }
            else if lang.starts_with("zh_TW") { "zh-TW" }
            else if lang.starts_with("zh") { "zh-CN" }
            else { "en" }
        } else {
            tag
        };

        let fallback_en = load_merged_map("en");
        let messages = if resolved == "en" {
            fallback_en.clone()
        } else {
            load_merged_map(resolved)
        };

        Self {
            tag: resolved.to_string(),
            messages,
            fallback_en,
        }
    }

    pub fn has_key(&self, key: &str) -> bool {
        self.messages.contains_key(key)
    }

    pub fn get(&self, key: &str, default_text: &str) -> String {
        if !key.is_empty() {
            if let Some(v) = self.messages.get(key) {
                return v.clone();
            }
            if let Some(v) = self.fallback_en.get(key) {
                return v.clone();
            }
        }
        default_text.to_string()
    }

    pub fn choice(&self, raw: &str) -> String {
        let key = match raw {
            "" | "auto" => "menu.choice.auto",
            "off" => "menu.choice.off",
            "on" => "menu.choice.on",
            "native" => "menu.choice.native",
            "ultra quality" => "menu.choice.ultra_quality",
            "quality" => "menu.choice.quality",
            "balanced" => "menu.choice.balanced",
            "performance" => "menu.choice.performance",
            "ultra performance" => "menu.choice.ultra_performance",
            "borderless" => "look.display.borderless",
            "windowed" => "look.display.windowed",
            "strong" => "look.intensity.strong",
            "medium" => "look.intensity.medium",
            "weak" => "look.intensity.weak",
            "boost" => "menu.choice.boost",
            "keys" => "look.prompts.keys",
            _ => return raw.to_string(),
        };
        self.get(key, raw)
    }
}

pub fn available_locales() -> Vec<String> {
    let mut dirs = vec![
        PathBuf::from("launcher/locales"),
        PathBuf::from("locales"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            dirs.insert(0, dir.join("locales"));
        }
    }
    let mut tags = Vec::new();
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|e| e.to_str()) == Some("json") {
                    if let Some(stem) = p.file_stem().and_then(|s| s.to_str()) {
                        if !tags.iter().any(|t| t == stem) {
                            tags.push(stem.to_string());
                        }
                    }
                }
            }
            if !tags.is_empty() {
                break;
            }
        }
    }
    tags.sort();
    let mut out = vec!["auto".to_string()];
    out.extend(tags);
    out
}
