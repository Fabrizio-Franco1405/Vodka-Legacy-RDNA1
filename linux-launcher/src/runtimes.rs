use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy)]
pub struct RuntimeItem {
    pub id: &'static str,
    pub name: &'static str,
    pub desc_key: &'static str,
    pub desc_fallback: &'static str,
    pub check_files: &'static [&'static str],
    pub url: &'static str,
    pub kind: InstallKind,
}

#[derive(Clone, Copy)]
pub enum InstallKind {
    ZipToRoot,
    DirectFile(&'static str),
    ZipToSubdir(&'static str),
}

pub const RUNTIMES: &[RuntimeItem] = &[
    RuntimeItem {
        id: "sdl3",
        name: "SDL3 3.4.20",
        desc_key: "runtimes.sdl3.desc",
        desc_fallback: "Window and controller support (SDL3.dll).",
        check_files: &["SDL3.dll"],
        url: "https://github.com/libsdl-org/SDL/releases/download/release-3.4.20/SDL3-3.4.20-win32-x64.zip",
        kind: InstallKind::ZipToRoot,
    },
    RuntimeItem {
        id: "fsr",
        name: "AMD FidelityFX 2.4.0 (FSR)",
        desc_key: "runtimes.fsr.desc",
        desc_fallback: "FSR upscaling and 2x frame generation.",
        check_files: &[
            "fsr/amd_fidelityfx_loader_dx12.dll",
            "fsr/amd_fidelityfx_upscaler_dx12.dll",
            "fsr/amd_fidelityfx_dx12.dll",
            "dittosr/amd_fidelityfx_dx12.dll",
            "amd_fidelityfx_dx12.dll",
        ],
        url: "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/signedbin/amd_fidelityfx_dx12.dll",
        kind: InstallKind::DirectFile("fsr/amd_fidelityfx_dx12.dll"),
    },
    RuntimeItem {
        id: "xess",
        name: "Intel XeSS 3.0.2",
        desc_key: "runtimes.xess.desc",
        desc_fallback: "XeSS upscaling and frame generation (libxess.dll).",
        check_files: &["xess/libxess.dll", "libxess.dll"],
        url: "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip",
        kind: InstallKind::ZipToSubdir("xess"),
    },
    RuntimeItem {
        id: "dlss",
        name: "NVIDIA DLSS 310.9.16",
        desc_key: "runtimes.dlss.desc",
        desc_fallback: "DLSS upscaling for GeForce RTX (nvngx_dlss.dll).",
        check_files: &["dlss/nvngx_dlss.dll", "nvngx_dlss.dll"],
        url: "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/lib/Windows_x86_64/rel/nvngx_dlss.dll",
        kind: InstallKind::DirectFile("dlss/nvngx_dlss.dll"),
    },
    RuntimeItem {
        id: "streamline",
        name: "NVIDIA Streamline 2.14.16",
        desc_key: "runtimes.streamline.desc",
        desc_fallback: "Streamline SDK runtime for Reflex / DLSS-G.",
        check_files: &["streamline/sl.interposer.dll", "sl.interposer.dll"],
        url: "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip",
        kind: InstallKind::ZipToSubdir("streamline"),
    },
];

fn exists_case_insensitive(root: &Path, rel: &str) -> bool {
    if root.join(rel).is_file() {
        return true;
    }
    let mut cur = root.to_path_buf();
    for part in rel.split('/') {
        let Ok(entries) = std::fs::read_dir(&cur) else {
            return false;
        };
        let found = entries
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(part));
        let Some(entry) = found else {
            return false;
        };
        cur = entry.path();
    }
    cur.is_file()
}

pub fn is_installed(vodka_dir: &str, item: &RuntimeItem) -> bool {
    let root = Path::new(vodka_dir);
    item.check_files
        .iter()
        .any(|rel| exists_case_insensitive(root, rel))
}

pub fn install_runtime(vodka_dir: &str, item: RuntimeItem) -> Result<String, String> {
    let root = PathBuf::from(vodka_dir);
    if !root.is_dir() {
        return Err("VODKA core folder does not exist.".into());
    }
    match item.kind {
        InstallKind::DirectFile(rel) => {
            let dest = root.join(rel);
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let st = Command::new("curl")
                .args(["-fSL", "--retry", "2", "-o"])
                .arg(&dest)
                .arg(item.url)
                .status()
                .map_err(|e| format!("curl failed: {e}"))?;
            if !st.success() {
                return Err(format!("Download failed for {}", item.name));
            }
            Ok(format!("Installed {}", item.name))
        }
        InstallKind::ZipToRoot | InstallKind::ZipToSubdir(_) => {
            let tmp = std::env::temp_dir().join(format!("vodka-rt-{}.zip", item.id));
            let st = Command::new("curl")
                .args(["-fSL", "--retry", "2", "-o"])
                .arg(&tmp)
                .arg(item.url)
                .status()
                .map_err(|e| format!("curl failed: {e}"))?;
            if !st.success() {
                return Err(format!("Download failed for {}", item.name));
            }
            let target_dir = match item.kind {
                InstallKind::ZipToSubdir(sub) => {
                    let d = root.join(sub);
                    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
                    d
                }
                _ => root.clone(),
            };
            let uz = Command::new("unzip")
                .args(["-o", "-q"])
                .arg(&tmp)
                .arg("-d")
                .arg(&target_dir)
                .status()
                .map_err(|e| format!("unzip failed: {e}"))?;
            let _ = std::fs::remove_file(&tmp);
            if !uz.success() {
                return Err(format!("Extract failed for {}", item.name));
            }
            Ok(format!("Installed {}", item.name))
        }
    }
}
