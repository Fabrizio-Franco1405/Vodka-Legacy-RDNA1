pub mod linux;
pub mod windows;

#[cfg(target_os = "windows")]
pub use self::windows::{
    build_launch_spec, config_path, is_game_busy, launch_vodka_async, validate_paths, BADGE_LABEL,
    WINDOW_TITLE,
};

#[cfg(not(target_os = "windows"))]
pub use self::linux::{
    build_launch_spec, config_path, is_game_busy, launch_vodka_async, validate_paths, BADGE_LABEL,
    WINDOW_TITLE,
};
