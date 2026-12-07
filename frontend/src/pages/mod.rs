pub mod activity_logs;
pub mod devices;
pub mod feeding;
pub mod monitoring;
pub mod notifications;
pub mod overview;
pub mod schedules;
pub mod settings;
pub mod water_management;

use chrono::{DateTime, Duration, Utc};

/// Format timestamp ke waktu lokal WIB (+7) yang ringkas dan mudah dibaca.
pub fn fmt_time_short(dt: DateTime<Utc>) -> String {
    let local = dt + Duration::hours(7);
    local.format("%H:%M:%S").to_string()
}

pub fn fmt_datetime(dt: DateTime<Utc>) -> String {
    let local = dt + Duration::hours(7);
    local.format("%d/%m/%Y %H:%M").to_string()
}

pub fn fmt_chart_label(dt: DateTime<Utc>, period: &str) -> String {
    let local = dt + Duration::hours(7);
    if period == "7d" {
        local.format("%d/%m %H:%M").to_string()
    } else {
        local.format("%H:%M").to_string()
    }
}
