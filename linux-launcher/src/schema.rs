#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Display,
    Upscaling,
    Quality,
    Effects,
    MouseKeyboard,
    Controller,
    GameLauncher,
    Folders,
    Advanced,
    Experimental,
}

impl Section {
    pub const ALL: [Section; 10] = [
        Section::Display,
        Section::Upscaling,
        Section::Quality,
        Section::Effects,
        Section::MouseKeyboard,
        Section::Controller,
        Section::GameLauncher,
        Section::Folders,
        Section::Advanced,
        Section::Experimental,
    ];

    pub fn locale_key(self) -> &'static str {
        match self {
            Section::Display => "look.tab.display",
            Section::Upscaling => "look.tab.upscaling",
            Section::Quality => "look.tab.quality",
            Section::Effects => "look.section.effects",
            Section::MouseKeyboard => "look.controls.mnk",
            Section::Controller => "look.section.pad",
            Section::GameLauncher => "look.section.menu",
            Section::Folders => "look.section.other",
            Section::Advanced => "look.tab.memory",
            Section::Experimental => "menu.page.untested",
        }
    }

    pub fn fallback_label(self) -> &'static str {
        match self {
            Section::Display => "Display",
            Section::Upscaling => "Upscaling & Frame Gen",
            Section::Quality => "Quality & World",
            Section::Effects => "Effects & Camera",
            Section::MouseKeyboard => "Mouse & Keyboard",
            Section::Controller => "Controller",
            Section::GameLauncher => "Game & Launcher",
            Section::Folders => "Folders",
            Section::Advanced => "Advanced",
            Section::Experimental => "Experimental",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Control {
    Toggle,
    Segmented(&'static [&'static str]),
    Dropdown(&'static [&'static str]),
    Text(&'static str),
}

#[derive(Clone, Copy, Debug)]
pub struct SettingDef {
    pub env_key: &'static str,
    pub label_key: &'static str,
    pub about_key: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub section: Section,
    pub default_val: &'static str,
    pub control: Control,
}

pub const SETTINGS: &[SettingDef] = &[
    // --- DISPLAY ---
    SettingDef { env_key: "LARP_PANEL_SCALE", label_key: "opt.LARP_PANEL_SCALE.label", about_key: "opt.LARP_PANEL_SCALE.about", title: "Performance Overlay Size", desc: "Scale multiplier for the performance overlay (e.g. 1.0).", section: Section::Display, default_val: "1.0", control: Control::Text("1.0") },
    SettingDef { env_key: "LARP_PIPELINE_BANNER", label_key: "opt.LARP_PIPELINE_BANNER.label", about_key: "opt.LARP_PIPELINE_BANNER.about", title: "Shader Progress Bar", desc: "Show shader compilation progress bar.", section: Section::Display, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_ULTRAWIDE", label_key: "opt.LARP_ULTRAWIDE.label", about_key: "opt.LARP_ULTRAWIDE.about", title: "Ultrawide", desc: "Enable ultrawide aspect ratio support.", section: Section::Display, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_DISPLAY_MODE", label_key: "look.start.display_mode.label", about_key: "look.start.display_mode.about", title: "Window Mode", desc: "Borderless or windowed mode.", section: Section::Display, default_val: "borderless", control: Control::Segmented(&["borderless", "windowed"]) },
    SettingDef { env_key: "LARP_RESOLUTION", label_key: "setting.resolution.label", about_key: "setting.resolution.about", title: "Resolution", desc: "Output resolution at startup.", section: Section::Display, default_val: "1920x1080", control: Control::Dropdown(&["1280x720", "1664x936", "1920x1080", "2560x1440", "3440x1440", "3840x2160"]) },
    SettingDef { env_key: "LARP_FRAME_RATE", label_key: "setting.frame_rate.label", about_key: "setting.frame_rate.about", title: "Frame Rate Cap", desc: "Target frame rate cap.", section: Section::Display, default_val: "", control: Control::Dropdown(&["", "30", "40", "60", "90", "120"]) },
    SettingDef { env_key: "LARP_NO_TEARING", label_key: "opt.LARP_NO_TEARING.label", about_key: "opt.LARP_NO_TEARING.about", title: "Disable Tearing", desc: "Disables DXGI ALLOW_TEARING flag.", section: Section::Display, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_STRETCH", label_key: "look.start.stretch.label", about_key: "look.start.stretch.about", title: "Stretch to Window", desc: "Fill the window instead of keeping aspect ratio.", section: Section::Display, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_HDR", label_key: "setting.hdr.label", about_key: "setting.hdr.about", title: "HDR10 Output", desc: "Enable native HDR10 output.", section: Section::Display, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_HDR_PAPER_WHITE", label_key: "setting.hdr_paper_white.label", about_key: "setting.hdr_paper_white.about", title: "HDR Paper White (nits)", desc: "SDR HUD brightness in HDR10.", section: Section::Display, default_val: "150", control: Control::Text("150") },
    SettingDef { env_key: "LARP_HDR_MAX_NITS", label_key: "setting.hdr_peak_nits.label", about_key: "setting.hdr_peak_nits.about", title: "HDR Peak Brightness (nits)", desc: "Peak display luminance.", section: Section::Display, default_val: "", control: Control::Text("Auto") },
    SettingDef { env_key: "LARP_EXPOSURE", label_key: "setting.exposure.label", about_key: "setting.exposure.about", title: "Exposure (EV)", desc: "Live brightness offset (-2.0 to +2.0).", section: Section::Display, default_val: "0.0", control: Control::Text("0.0") },

    // --- UPSCALING & FRAME GEN ---
    SettingDef { env_key: "LARP_UPSCALER", label_key: "setting.upscaler.label", about_key: "setting.upscaler.about", title: "Upscaler", desc: "Upscaling backend.", section: Section::Upscaling, default_val: "fsr", control: Control::Segmented(&["off", "fsr", "dlss", "dittosr"]) },
    SettingDef { env_key: "LARP_UPSCALER_SCALE", label_key: "setting.upscaler_mode.label", about_key: "setting.upscaler_mode.about", title: "Upscaler Mode", desc: "Internal render resolution factor.", section: Section::Upscaling, default_val: "performance", control: Control::Dropdown(&["native", "ultra quality", "quality", "balanced", "performance", "ultra performance"]) },
    SettingDef { env_key: "LARP_SHARPENING", label_key: "setting.upscaler_sharpening.label", about_key: "setting.upscaler_sharpening.about", title: "Upscaler Sharpening", desc: "Post-upscale sharpening (off or 0.0..1.0).", section: Section::Upscaling, default_val: "off", control: Control::Text("off") },
    SettingDef { env_key: "LARP_FRAME_GENERATION", label_key: "setting.frame_generation.label", about_key: "setting.frame_generation.about", title: "Frame Generation", desc: "Generated frames multiplier.", section: Section::Upscaling, default_val: "off", control: Control::Segmented(&["off", "2x", "3x", "4x"]) },
    SettingDef { env_key: "LARP_FRAME_GENERATOR", label_key: "setting.frame_generator.label", about_key: "setting.frame_generator.about", title: "Frame Generator", desc: "Frame generation backend.", section: Section::Upscaling, default_val: "fsr", control: Control::Dropdown(&["fsr", "mvfg", "dlss", "ditto"]) },
    SettingDef { env_key: "LARP_FG_HUDLESS", label_key: "opt.LARP_FG_HUDLESS.label", about_key: "opt.LARP_FG_HUDLESS.about", title: "FG HUD-less Capture", desc: "Exclude UI from frame generation.", section: Section::Upscaling, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_FG_CAR_FIX", label_key: "opt.LARP_FG_CAR_FIX.label", about_key: "opt.LARP_FG_CAR_FIX.about", title: "FSR3 Car Disocclusion Fix", desc: "Prevents vehicle smearing in FSR 3.1.", section: Section::Upscaling, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_FG_EDGE_FIX", label_key: "opt.LARP_FG_EDGE_FIX.label", about_key: "opt.LARP_FG_EDGE_FIX.about", title: "FSR3 Screen Edge Fix", desc: "Fades smeared edges during camera motion.", section: Section::Upscaling, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_REFLEX", label_key: "setting.reflex.label", about_key: "setting.reflex.about", title: "NVIDIA Reflex", desc: "Low latency mode.", section: Section::Upscaling, default_val: "on", control: Control::Segmented(&["off", "on", "boost"]) },

    // --- QUALITY & WORLD ---
    SettingDef { env_key: "LARP_TEXTURE_DETAIL", label_key: "setting.texture_detail.label", about_key: "setting.texture_detail.about", title: "Texture Detail", desc: "Lower texture mip levels to save VRAM.", section: Section::Quality, default_val: "0", control: Control::Segmented(&["0", "1", "2"]) },
    SettingDef { env_key: "LARP_SKIP_SHADOW_MESH", label_key: "opt.LARP_SKIP_SHADOW_MESH.label", about_key: "opt.LARP_SKIP_SHADOW_MESH.about", title: "Shadow Mesh Mode", desc: "0 = full, far = skip distant, 1 = skip all.", section: Section::Quality, default_val: "0", control: Control::Segmented(&["0", "far", "1"]) },
    SettingDef { env_key: "LARP_ALLOW_NO_RT", label_key: "opt.LARP_ALLOW_NO_RT.label", about_key: "opt.LARP_ALLOW_NO_RT.about", title: "Allow Non-RT GPU", desc: "Required for RDNA1 / Pascal / Volta.", section: Section::Quality, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_WEATHER_FIX", label_key: "setting.weather_fix.label", about_key: "setting.weather_fix.about", title: "Weather Fix", desc: "Fixes stuck weather in build 1.0.2.1.", section: Section::Quality, default_val: "0", control: Control::Toggle },

    // --- EFFECTS & CAMERA ---
    SettingDef { env_key: "LARP_HEAT_HAZE", label_key: "opt.LARP_HEAT_HAZE.label", about_key: "opt.LARP_HEAT_HAZE.about", title: "Heat Haze", desc: "Atmospheric heat shimmer distortion.", section: Section::Effects, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_DARK_EDGES", label_key: "opt.LARP_DARK_EDGES.label", about_key: "opt.LARP_DARK_EDGES.about", title: "Dark Screen Edges", desc: "Dark border effect on screen edges.", section: Section::Effects, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_AIM_VIGNETTE", label_key: "opt.LARP_AIM_VIGNETTE.label", about_key: "opt.LARP_AIM_VIGNETTE.about", title: "Aim and Speed Vignette", desc: "Dynamic vignette when aiming or driving fast.", section: Section::Effects, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_VIGNETTE", label_key: "opt.LARP_VIGNETTE.label", about_key: "opt.LARP_VIGNETTE.about", title: "Vignette", desc: "Subtle darkening around screen corners.", section: Section::Effects, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_DEPTH_OF_FIELD", label_key: "opt.LARP_DEPTH_OF_FIELD.label", about_key: "opt.LARP_DEPTH_OF_FIELD.about", title: "Depth of Field", desc: "Blurs background outside camera focus.", section: Section::Effects, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_FIRST_PERSON", label_key: "setting.first_person.label", about_key: "setting.first_person.about", title: "First-Person View", desc: "Enable first-person camera at startup (F7).", section: Section::Effects, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_HUD_PLACEMENT", label_key: "setting.hud_placement.label", about_key: "setting.hud_placement.about", title: "HUD Placement", desc: "Radar placement on ultrawide.", section: Section::Effects, default_val: "centered", control: Control::Segmented(&["centered", "screen edges"]) },
    SettingDef { env_key: "LARP_HUD_SCALE", label_key: "setting.hud_scale.label", about_key: "setting.hud_scale.about", title: "HUD Scale", desc: "Radar scale factor.", section: Section::Effects, default_val: "100%", control: Control::Dropdown(&["50%", "75%", "100%", "125%", "150%"]) },
    SettingDef { env_key: "LARP_PERF_OVERLAY", label_key: "look.start.perf_overlay.label", about_key: "look.start.perf_overlay.about", title: "Performance Overlay (F9)", desc: "Show FPS and VRAM panel at startup.", section: Section::Effects, default_val: "off", control: Control::Segmented(&["off", "mini", "medium"]) },
    SettingDef { env_key: "LARP_SKIP_INTRO", label_key: "opt.LARP_SKIP_INTRO.label", about_key: "opt.LARP_SKIP_INTRO.about", title: "Skip Intro Movie", desc: "Skip startup intro straight to menu.", section: Section::Effects, default_val: "0", control: Control::Toggle },

    // --- MOUSE & KEYBOARD ---
    SettingDef { env_key: "LARP_CONTROLS", label_key: "look.start.controls.label", about_key: "look.start.controls.about", title: "Input Mode", desc: "Active input devices.", section: Section::MouseKeyboard, default_val: "auto", control: Control::Segmented(&["auto", "mnk", "pad"]) },
    SettingDef { env_key: "LARP_MOUSE_CAMERA", label_key: "opt.LARP_MOUSE_CAMERA.label", about_key: "opt.LARP_MOUSE_CAMERA.about", title: "Mouse Camera", desc: "Direct 1:1 mouse or right-stick emulation.", section: Section::MouseKeyboard, default_val: "direct", control: Control::Segmented(&["direct", "stick"]) },
    SettingDef { env_key: "LARP_MOUSE_SENS", label_key: "look.start.sensitivity.label", about_key: "look.start.sensitivity.about", title: "Mouse Sensitivity", desc: "Mouse look sensitivity multiplier.", section: Section::MouseKeyboard, default_val: "1.0", control: Control::Text("1.0") },
    SettingDef { env_key: "LARP_MOUSE_INVERT_Y", label_key: "look.start.invert_y.label", about_key: "look.start.invert_y.about", title: "Invert Mouse Y", desc: "Invert vertical mouse look.", section: Section::MouseKeyboard, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_WHEEL_SCROLL_INVERT", label_key: "look.start.wheel_invert.label", about_key: "look.start.wheel_invert.about", title: "Invert Scroll Wheel", desc: "Invert weapon/radio scroll direction.", section: Section::MouseKeyboard, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_VEHICLE_AUTO_CENTER", label_key: "look.start.vehicle_auto_center.label", about_key: "look.start.vehicle_auto_center.about", title: "Vehicle Camera Auto-Center", desc: "Auto-center camera while driving.", section: Section::MouseKeyboard, default_val: "1", control: Control::Segmented(&["1", "auto", "0"]) },
    SettingDef { env_key: "LARP_KEYBOARD_DRIVING", label_key: "controls.keyboard_driving.label", about_key: "controls.about.keyboard_driving", title: "Keyboard Driving", desc: "WASD gas/brake/steer.", section: Section::MouseKeyboard, default_val: "1", control: Control::Toggle },

    // --- CONTROLLER ---
    SettingDef { env_key: "LARP_HIDE_PAD_CURSOR", label_key: "opt.LARP_HIDE_PAD_CURSOR.label", about_key: "opt.LARP_HIDE_PAD_CURSOR.about", title: "Hide Controller Cursor", desc: "Hide mouse cursor automatically when using a gamepad.", section: Section::Controller, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_PROMPTS", label_key: "look.start.prompts.label", about_key: "look.start.prompts.about", title: "Button Prompts", desc: "In-game button icon style.", section: Section::Controller, default_val: "auto", control: Control::Dropdown(&["auto", "keys", "xbox", "playstation"]) },
    SettingDef { env_key: "LARP_DS_TRIGGERS", label_key: "look.start.ds_triggers.label", about_key: "look.start.ds_triggers.about", title: "DualSense Adaptive Triggers", desc: "Native PS5 adaptive triggers.", section: Section::Controller, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_DS_TRIGGER_STRENGTH", label_key: "look.start.ds_trigger_strength.label", about_key: "look.start.ds_trigger_strength.about", title: "Trigger Strength", desc: "Adaptive trigger resistance intensity.", section: Section::Controller, default_val: "strong", control: Control::Dropdown(&["strong", "medium", "weak", "off"]) },
    SettingDef { env_key: "LARP_DS_LIGHTBAR", label_key: "look.start.ds_lightbar.label", about_key: "look.start.ds_lightbar.about", title: "DualSense Lightbar", desc: "LED lightbar color override.", section: Section::Controller, default_val: "", control: Control::Text("Dynamic") },
    SettingDef { env_key: "LARP_DS_HAPTICS", label_key: "look.start.ds_haptics.label", about_key: "look.start.ds_haptics.about", title: "DualSense Haptics (USB)", desc: "Route PadHaptics to USB actuators.", section: Section::Controller, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_HAPTICS_GAIN_DB", label_key: "look.start.haptics_gain.label", about_key: "look.start.haptics_gain.about", title: "Haptics Gain (dB)", desc: "Gain in dB (0 to 14).", section: Section::Controller, default_val: "8.0", control: Control::Text("8.0") },

    // --- GAME & LAUNCHER ---
    SettingDef { env_key: "VODKA_DISCORD_RPC", label_key: "opt.VODKA_DISCORD_RPC.label", about_key: "opt.VODKA_DISCORD_RPC.about", title: "Discord Rich Presence", desc: "Show Grand Theft Auto VI activity on Discord while playing.", section: Section::GameLauncher, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_LANGUAGE", label_key: "setting.language.label", about_key: "setting.language.about", title: "Language", desc: "UI, overlay and launcher language.", section: Section::GameLauncher, default_val: "auto", control: Control::Dropdown(&["auto", "es", "en", "pt-BR", "fr", "de", "it", "pl", "ru", "tr", "zh-CN", "zh-TW"]) },
    SettingDef { env_key: "LARP_DSP_REVERB", label_key: "opt.LARP_DSP_REVERB.label", about_key: "opt.LARP_DSP_REVERB.about", title: "Audio Convolution Reverb", desc: "Disable (0) to reduce CPU audio stutter.", section: Section::GameLauncher, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_NO_MODS", label_key: "opt.LARP_NO_MODS.label", about_key: "opt.LARP_NO_MODS.about", title: "Disable Mods (.dll/.asi)", desc: "Skip loading files from mods/.", section: Section::GameLauncher, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_NO_ADVISOR", label_key: "look.start.advisor.label", about_key: "look.start.advisor.about", title: "Silence Startup Advisor", desc: "Hide startup advisor warnings.", section: Section::GameLauncher, default_val: "0", control: Control::Toggle },

    // --- FOLDERS ---
    SettingDef { env_key: "LARP_PIPELINE_CACHE_DIR", label_key: "opt.LARP_PIPELINE_CACHE_DIR.label", about_key: "opt.LARP_PIPELINE_CACHE_DIR.about", title: "Pipeline Cache Folder", desc: "Custom Windows path (Z:...) for pipeline cache.", section: Section::Folders, default_val: "", control: Control::Text("Auto") },
    SettingDef { env_key: "LARP_SHADER_REPLACE", label_key: "opt.LARP_SHADER_REPLACE.label", about_key: "opt.LARP_SHADER_REPLACE.about", title: "Shader Replace Folder", desc: "Custom replacement shaders path or 0.", section: Section::Folders, default_val: "", control: Control::Text("Auto") },

    // --- ADVANCED ---
    SettingDef { env_key: "LARP_RT_FAST_TRACE", label_key: "opt.LARP_RT_FAST_TRACE.label", about_key: "opt.LARP_RT_FAST_TRACE.about", title: "RT Fast Trace", desc: "Faster ray-tracing traversal at slight precision cost.", section: Section::Advanced, default_val: "0", control: Control::Toggle },
    SettingDef { env_key: "LARP_AMD_GLASS_PREPASS", label_key: "opt.LARP_AMD_GLASS_PREPASS.label", about_key: "opt.LARP_AMD_GLASS_PREPASS.about", title: "AMD Glass Prepass", desc: "AMD-specific glass prepass optimization.", section: Section::Advanced, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_ADAPTIVE_MIP_LIMITS", label_key: "opt.LARP_ADAPTIVE_MIP_LIMITS.label", about_key: "opt.LARP_ADAPTIVE_MIP_LIMITS.about", title: "Adaptive MIP Limits", desc: "Dynamically adjust texture MIP budgets under VRAM pressure.", section: Section::Advanced, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_PRELOAD_THREADS", label_key: "opt.LARP_PRELOAD_THREADS.label", about_key: "opt.LARP_PRELOAD_THREADS.about", title: "Pipeline Worker Threads", desc: "Background shader compiler threads.", section: Section::Advanced, default_val: "", control: Control::Dropdown(&["", "low", "medium", "high", "max"]) },
    SettingDef { env_key: "LARP_PIPELINE_WAIT_MS", label_key: "opt.LARP_PIPELINE_WAIT_MS.label", about_key: "opt.LARP_PIPELINE_WAIT_MS.about", title: "Per-Frame Pipeline Wait (ms)", desc: "Wait budget per frame to prevent hitches.", section: Section::Advanced, default_val: "0", control: Control::Text("0") },
    SettingDef { env_key: "LARP_PIPELINE_BLOBS", label_key: "opt.LARP_PIPELINE_BLOBS.label", about_key: "opt.LARP_PIPELINE_BLOBS.about", title: "Disk Pipeline Blobs", desc: "Persist compiled pipelines to disk.", section: Section::Advanced, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_KEEP_DRAWN_PIPELINES", label_key: "opt.LARP_KEEP_DRAWN_PIPELINES.label", about_key: "opt.LARP_KEEP_DRAWN_PIPELINES.about", title: "Keep Drawn Pipelines", desc: "Keep drawn pipelines resident in RAM.", section: Section::Advanced, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_STREAM_CATEGORIES", label_key: "opt.LARP_STREAM_CATEGORIES.label", about_key: "opt.LARP_STREAM_CATEGORIES.about", title: "Stream Category Scaling", desc: "How streaming budgets scale on 8 GB GPUs.", section: Section::Advanced, default_val: "keep", control: Control::Segmented(&["keep", "scale"]) },

    // --- EXPERIMENTAL ---
    SettingDef { env_key: "LARP_COHERENT_VIEWS", label_key: "opt.LARP_COHERENT_VIEWS.label", about_key: "opt.LARP_COHERENT_VIEWS.about", title: "Coherent UAV Views (AMD)", desc: "Fixes AMD RDNA cross-CU L0 cache staleness.", section: Section::Experimental, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_WINE_NO_SPARSE", label_key: "opt.LARP_WINE_NO_SPARSE.label", about_key: "opt.LARP_WINE_NO_SPARSE.about", title: "Wine No Sparse Buffers", desc: "Avoid tiled buffers under Proton/vkd3d-proton.", section: Section::Experimental, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_RESIDENCY_PRIORITY", label_key: "opt.LARP_RESIDENCY_PRIORITY.label", about_key: "opt.LARP_RESIDENCY_PRIORITY.about", title: "Residency Priority", desc: "Prioritize render targets in VRAM.", section: Section::Experimental, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_RESIDENCY_ALIAS_POOL", label_key: "opt.LARP_RESIDENCY_ALIAS_POOL.label", about_key: "opt.LARP_RESIDENCY_ALIAS_POOL.about", title: "Alias Pool High Priority", desc: "Protect shared alias pool on 8 GB GPUs.", section: Section::Experimental, default_val: "1", control: Control::Toggle },
    SettingDef { env_key: "LARP_D3D12_DRED", label_key: "opt.LARP_D3D12_DRED.label", about_key: "opt.LARP_D3D12_DRED.about", title: "D3D12 DRED Diagnostics", desc: "Capture GPU fault address on device removal.", section: Section::Experimental, default_val: "0", control: Control::Toggle },
];
