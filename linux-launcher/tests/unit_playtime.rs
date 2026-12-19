use vodka_linux_launcher::playtime::{format_last_played, format_playtime, now_epoch};

#[test]
fn playtime_zero_seconds() {
    assert_eq!(format_playtime(0, false), "0 min");
    assert_eq!(format_playtime(0, true), "0 min");
}

#[test]
fn playtime_under_one_minute() {
    assert_eq!(format_playtime(1, false), "< 1 min");
    assert_eq!(format_playtime(59, true), "< 1 min");
}

#[test]
fn playtime_exact_minutes_and_hours() {
    assert_eq!(format_playtime(60, false), "1 min");
    assert_eq!(format_playtime(3600, false), "1 h");
    assert_eq!(format_playtime(7200, true), "2 h");
}

#[test]
fn playtime_hours_and_minutes_combined() {
    assert_eq!(format_playtime(3660, false), "1 h 1 min");
    assert_eq!(format_playtime(5400, true), "1 h 30 min");
}

#[test]
fn last_played_none_returns_never() {
    assert_eq!(format_last_played(None, false), "Never");
    assert_eq!(format_last_played(None, true), "Nunca");
}

#[test]
fn last_played_just_now() {
    let now = now_epoch();
    assert_eq!(format_last_played(Some(now), false), "Just now");
    assert_eq!(format_last_played(Some(now), true), "Hace un momento");
}

#[test]
fn last_played_minutes_and_hours_ago() {
    let now = now_epoch();
    assert!(format_last_played(Some(now.saturating_sub(300)), true).contains("5 min"));
    assert!(format_last_played(Some(now.saturating_sub(7200)), false).contains("2 h"));
}

#[test]
fn last_played_corrupt_or_extreme_epoch_never_panics() {
    let res_max = format_last_played(Some(u64::MAX), false);
    assert!(!res_max.is_empty());
    let res_zero = format_last_played(Some(0), true);
    assert!(!res_zero.is_empty());
}
