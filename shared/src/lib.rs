pub mod models;

pub use models::*;

/// The newest readings remain visible after the ESP32 stops uploading.
/// A repeated snapshot must not displace an earlier distinct measurement.
pub fn latest_chart_readings(mut rows: Vec<SensorReading>) -> Vec<SensorReading> {
    rows.retain(|r| r.thingspeak_entry_id.is_some());
    rows.sort_by_key(|r| (r.recorded_at, r.id));
    let mut seen = std::collections::HashSet::new();
    rows.retain(|r| seen.insert(r.thingspeak_entry_id));
    rows.split_off(rows.len().saturating_sub(48))
}

/// Keep the same time window and sampling rules in the API and WASM chart.
pub fn chart_window(period: &str) -> Option<chrono::Duration> {
    Some(match period {
        "10m" => chrono::Duration::minutes(10),
        "1h" => chrono::Duration::hours(1),
        "6h" => chrono::Duration::hours(6),
        "24h" => chrono::Duration::hours(24),
        "7d" => chrono::Duration::days(7),
        _ => return None,
    })
}

pub fn chart_readings(
    mut rows: Vec<SensorReading>,
    since: chrono::DateTime<chrono::Utc>,
) -> Vec<SensorReading> {
    rows.retain(|r| r.recorded_at >= since && r.thingspeak_entry_id.is_some());
    rows.sort_unstable_by_key(|r| (r.recorded_at, r.id));
    let mut seen = std::collections::HashSet::new();
    rows.retain(|r| seen.insert(r.thingspeak_entry_id));
    if rows.len() <= 48 {
        return rows;
    }
    (0..48)
        .map(|i| rows[i * (rows.len() - 1) / 47].clone())
        .collect()
}
