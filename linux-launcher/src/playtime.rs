use chrono::{Datelike, Local, TimeZone, Weekday};

pub fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn format_playtime(total_secs: u64, _es: bool) -> String {
    if total_secs == 0 {
        return "0 min".into();
    }
    if total_secs < 60 {
        return "< 1 min".into();
    }
    let mins = (total_secs / 60) % 60;
    let hours = total_secs / 3600;
    if hours == 0 {
        format!("{mins} min")
    } else if mins == 0 {
        format!("{hours} h")
    } else {
        format!("{hours} h {mins} min")
    }
}

fn weekday_name(w: Weekday, es: bool) -> &'static str {
    if es {
        match w {
            Weekday::Mon => "lunes",
            Weekday::Tue => "martes",
            Weekday::Wed => "miércoles",
            Weekday::Thu => "jueves",
            Weekday::Fri => "viernes",
            Weekday::Sat => "sábado",
            Weekday::Sun => "domingo",
        }
    } else {
        match w {
            Weekday::Mon => "Monday",
            Weekday::Tue => "Tuesday",
            Weekday::Wed => "Wednesday",
            Weekday::Thu => "Thursday",
            Weekday::Fri => "Friday",
            Weekday::Sat => "Saturday",
            Weekday::Sun => "Sunday",
        }
    }
}

pub fn format_last_played(epoch: Option<u64>, es: bool) -> String {
    let Some(ts) = epoch else {
        return if es { "Nunca".into() } else { "Never".into() };
    };
    let Some(dt) = Local.timestamp_opt(ts as i64, 0).single() else {
        return if es { "Desconocido".into() } else { "Unknown".into() };
    };

    let now = Local::now();
    let diff = now.signed_duration_since(dt);
    let secs = diff.num_seconds();

    if secs < 60 {
        return if es { "Hace un momento".into() } else { "Just now".into() };
    }
    if secs < 3600 {
        let m = secs / 60;
        return if es { format!("Hace {m} min") } else { format!("{m} min ago") };
    }

    let days_diff = (now.date_naive() - dt.date_naive()).num_days();
    if days_diff == 0 {
        let h = secs / 3600;
        return if es { format!("Hace {h} h") } else { format!("{h} h ago") };
    }
    if days_diff == 1 {
        let hm = dt.format("%H:%M");
        return if es { format!("Ayer, {hm}") } else { format!("Yesterday, {hm}") };
    }
    if (2..=6).contains(&days_diff) {
        let w = weekday_name(dt.weekday(), es);
        let hm = dt.format("%H:%M");
        return if es { format!("El {w}, {hm}") } else { format!("{w}, {hm}") };
    }

    dt.format("%d/%m/%Y %H:%M").to_string()
}
