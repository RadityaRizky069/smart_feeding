use aquasense_shared::{
    ActivityLogItem, DeviceInfo, DeviceMode, FeedingLog, FeedingSchedule, NotificationItem,
    SensorReading, SystemSettings, WaterChangeLog, WaterChangeSchedule, WaterChangeState,
};
use chrono::{DateTime, Utc};
use sqlx::{FromRow, SqlitePool};

pub fn parse_dt(raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}

pub fn parse_opt_dt(raw: Option<String>) -> Option<DateTime<Utc>> {
    raw.map(|s| parse_dt(&s))
}

/// Preferensi simulator perangkat virtual yang tersimpan di baris perangkat utama.
pub async fn device_sim_enabled(pool: &SqlitePool) -> bool {
    sqlx::query_scalar::<_, i64>("SELECT sim_device_enabled FROM devices WHERE id = ?1")
        .bind(crate::database::DEFAULT_DEVICE_ID)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten()
        .map(|flag| flag != 0)
        .unwrap_or(false)
}

#[derive(Debug, FromRow)]
pub struct DeviceRow {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub mode: String,
    pub connection_status: String,
    pub mqtt_status: String,
    pub firmware_version: Option<String>,
    pub last_seen: String,
    pub has_turbidity_sensor: i64,
    pub has_do_sensor: i64,
    pub has_leak_sensor: i64,
    pub has_feeder_actuator: i64,
    pub has_drain_pump: i64,
    pub has_fill_pump: i64,
    pub mqtt_verified: i64,
}

impl From<DeviceRow> for DeviceInfo {
    fn from(r: DeviceRow) -> Self {
        Self {
            id: r.id,
            name: r.name,
            device_type: r.device_type,
            mode: DeviceMode::from_str_lossy(&r.mode),
            connection_status: r.connection_status,
            mqtt_status: r.mqtt_status,
            firmware_version: r.firmware_version,
            last_seen: parse_dt(&r.last_seen),
            has_turbidity_sensor: r.has_turbidity_sensor != 0,
            has_do_sensor: r.has_do_sensor != 0,
            has_leak_sensor: r.has_leak_sensor != 0,
            has_feeder_actuator: r.has_feeder_actuator != 0,
            has_drain_pump: r.has_drain_pump != 0,
            has_fill_pump: r.has_fill_pump != 0,
            mqtt_verified: r.mqtt_verified != 0,
        }
    }
}

#[derive(Debug, FromRow)]
pub struct SettingsRow {
    pub aquarium_name: String,
    pub aquarium_description: String,
    pub fish_count: i64,
    pub timezone: String,
    pub date_format: String,
    pub temp_min: f64,
    pub temp_max: f64,
    pub ph_min: f64,
    pub ph_max: f64,
    pub water_level_min: f64,
    pub water_level_max: f64,
    pub default_feeding_portion: String,
    pub default_feeding_grams: f64,
    pub max_feedings_per_day: i64,
    pub feeding_cooldown_secs: i64,
    pub water_target_level: f64,
    pub water_change_percent: f64,
    pub water_safety_min: f64,
    pub water_safety_max: f64,
    pub water_max_duration_secs: i64,
    pub auto_feeding_enabled: i64,
    pub auto_water_change_enabled: i64,
    pub theme: String,
    pub reduce_motion: i64,
    pub updated_at: String,
}

impl From<SettingsRow> for SystemSettings {
    fn from(r: SettingsRow) -> Self {
        Self {
            aquarium_name: r.aquarium_name,
            aquarium_description: r.aquarium_description,
            fish_count: r.fish_count as i32,
            timezone: r.timezone,
            date_format: r.date_format,
            temp_min: r.temp_min,
            temp_max: r.temp_max,
            ph_min: r.ph_min,
            ph_max: r.ph_max,
            water_level_min: r.water_level_min,
            water_level_max: r.water_level_max,
            default_feeding_portion: r.default_feeding_portion,
            default_feeding_grams: r.default_feeding_grams,
            max_feedings_per_day: r.max_feedings_per_day as i32,
            feeding_cooldown_secs: r.feeding_cooldown_secs as i32,
            water_target_level: r.water_target_level,
            water_change_percent: r.water_change_percent,
            water_safety_min: r.water_safety_min,
            water_safety_max: r.water_safety_max,
            water_max_duration_secs: r.water_max_duration_secs as i32,
            auto_feeding_enabled: r.auto_feeding_enabled != 0,
            auto_water_change_enabled: r.auto_water_change_enabled != 0,
            theme: r.theme,
            reduce_motion: r.reduce_motion != 0,
            updated_at: parse_dt(&r.updated_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct SensorRow {
    pub id: i64,
    pub device_id: String,
    pub temperature: f64,
    pub ph: f64,
    pub water_level: f64,
    pub turbidity: Option<f64>,
    pub dissolved_oxygen: Option<f64>,
    pub leak_detected: i64,
    pub sensor_error: i64,
    pub is_simulated: i64,
    pub recorded_at: String,
}

impl From<SensorRow> for SensorReading {
    fn from(r: SensorRow) -> Self {
        Self {
            id: r.id,
            device_id: r.device_id,
            temperature: r.temperature,
            ph: r.ph,
            water_level: r.water_level,
            turbidity: r.turbidity,
            dissolved_oxygen: r.dissolved_oxygen,
            leak_detected: r.leak_detected != 0,
            sensor_error: r.sensor_error != 0,
            is_simulated: r.is_simulated != 0,
            recorded_at: parse_dt(&r.recorded_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct FeedingScheduleRow {
    pub id: String,
    pub device_id: String,
    pub label: String,
    pub time_hhmm: String,
    pub days_csv: String,
    pub portion_size: String,
    pub portion_grams: f64,
    pub enabled: i64,
    pub last_triggered_at: Option<String>,
}

impl From<FeedingScheduleRow> for FeedingSchedule {
    fn from(r: FeedingScheduleRow) -> Self {
        let days = r
            .days_csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        Self {
            id: r.id,
            device_id: r.device_id,
            label: r.label,
            time_hhmm: r.time_hhmm,
            days,
            portion_size: r.portion_size,
            portion_grams: r.portion_grams,
            enabled: r.enabled != 0,
            last_triggered_at: parse_opt_dt(r.last_triggered_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct FeedingLogRow {
    pub id: String,
    pub command_id: String,
    pub device_id: String,
    pub portion_size: String,
    pub portion_grams: f64,
    pub status: String,
    pub source: String,
    pub is_simulated: i64,
    pub error_message: Option<String>,
    pub executed_at: String,
}

impl From<FeedingLogRow> for FeedingLog {
    fn from(r: FeedingLogRow) -> Self {
        Self {
            id: r.id,
            command_id: r.command_id,
            device_id: r.device_id,
            portion_size: r.portion_size,
            portion_grams: r.portion_grams,
            status: r.status,
            source: r.source,
            is_simulated: r.is_simulated != 0,
            error_message: r.error_message,
            executed_at: parse_dt(&r.executed_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct WaterChangeScheduleRow {
    pub id: String,
    pub device_id: String,
    pub label: String,
    pub time_hhmm: String,
    pub days_csv: String,
    pub target_change_percent: f64,
    pub target_level_percent: f64,
    pub enabled: i64,
    pub last_triggered_at: Option<String>,
}

impl From<WaterChangeScheduleRow> for WaterChangeSchedule {
    fn from(r: WaterChangeScheduleRow) -> Self {
        let days = r
            .days_csv
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        Self {
            id: r.id,
            device_id: r.device_id,
            label: r.label,
            time_hhmm: r.time_hhmm,
            days,
            target_change_percent: r.target_change_percent,
            target_level_percent: r.target_level_percent,
            enabled: r.enabled != 0,
            last_triggered_at: parse_opt_dt(r.last_triggered_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct WaterChangeLogRow {
    pub id: String,
    pub command_id: String,
    pub device_id: String,
    pub state: String,
    pub source: String,
    pub is_simulated: i64,
    pub initial_level: f64,
    pub final_level: Option<f64>,
    pub target_level: f64,
    pub target_change_percent: f64,
    pub duration_secs: Option<i64>,
    pub failure_reason: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
}

impl From<WaterChangeLogRow> for WaterChangeLog {
    fn from(r: WaterChangeLogRow) -> Self {
        let state = match r.state.as_str() {
            "PRE_CHECK" => WaterChangeState::PreCheck,
            "DRAINING" => WaterChangeState::Draining,
            "FILLING" => WaterChangeState::Filling,
            "VERIFYING" => WaterChangeState::Verifying,
            "COMPLETED" => WaterChangeState::Completed,
            "FAILED" => WaterChangeState::Failed,
            "STOPPED" => WaterChangeState::Stopped,
            _ => WaterChangeState::Idle,
        };
        Self {
            id: r.id,
            command_id: r.command_id,
            device_id: r.device_id,
            state,
            source: r.source,
            is_simulated: r.is_simulated != 0,
            initial_level: r.initial_level,
            final_level: r.final_level,
            target_level: r.target_level,
            target_change_percent: r.target_change_percent,
            duration_secs: r.duration_secs,
            failure_reason: r.failure_reason,
            started_at: parse_dt(&r.started_at),
            completed_at: parse_opt_dt(r.completed_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct NotificationRow {
    pub id: String,
    pub device_id: String,
    pub severity: String,
    pub category: String,
    pub title: String,
    pub message: String,
    pub is_read: i64,
    pub created_at: String,
}

impl From<NotificationRow> for NotificationItem {
    fn from(r: NotificationRow) -> Self {
        Self {
            id: r.id,
            device_id: r.device_id,
            severity: r.severity,
            category: r.category,
            title: r.title,
            message: r.message,
            is_read: r.is_read != 0,
            created_at: parse_dt(&r.created_at),
        }
    }
}

#[derive(Debug, FromRow)]
pub struct ActivityLogRow {
    pub id: String,
    pub device_id: String,
    pub category: String,
    pub status: String,
    pub title: String,
    pub details: String,
    pub is_simulated: i64,
    pub created_at: String,
}

impl From<ActivityLogRow> for ActivityLogItem {
    fn from(r: ActivityLogRow) -> Self {
        Self {
            id: r.id,
            device_id: r.device_id,
            category: r.category,
            status: r.status,
            title: r.title,
            details: r.details,
            is_simulated: r.is_simulated != 0,
            created_at: parse_dt(&r.created_at),
        }
    }
}

pub async fn get_settings(pool: &SqlitePool) -> Result<SystemSettings, sqlx::Error> {
    let row: SettingsRow = sqlx::query_as("SELECT * FROM system_settings WHERE id = 1")
        .fetch_one(pool)
        .await?;
    Ok(row.into())
}

pub async fn get_primary_device(pool: &SqlitePool) -> Result<DeviceInfo, sqlx::Error> {
    let row: DeviceRow = sqlx::query_as("SELECT * FROM devices ORDER BY created_at ASC LIMIT 1")
        .fetch_one(pool)
        .await?;
    Ok(row.into())
}

pub async fn get_latest_sensor(
    pool: &SqlitePool,
    device_id: &str,
) -> Result<Option<SensorReading>, sqlx::Error> {
    let row: Option<SensorRow> = sqlx::query_as(
        "SELECT * FROM sensor_readings WHERE device_id = ?1 ORDER BY recorded_at DESC, id DESC LIMIT 1",
    )
    .bind(device_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(Into::into))
}
