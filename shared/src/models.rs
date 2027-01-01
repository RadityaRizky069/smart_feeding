use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Mode operasi perangkat IoT
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceMode {
    Simulation,
    Hardware,
    ThingSpeak,
}

impl DeviceMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            DeviceMode::Simulation => "simulation",
            DeviceMode::Hardware => "hardware",
            DeviceMode::ThingSpeak => "thingspeak",
        }
    }

    pub fn from_str_lossy(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "hardware" => DeviceMode::Hardware,
            "thingspeak" => DeviceMode::ThingSpeak,
            _ => DeviceMode::Simulation,
        }
    }
}

/// State machine proses pergantian air otomatis
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WaterChangeState {
    Idle,
    PreCheck,
    Draining,
    Filling,
    Verifying,
    Completed,
    Failed,
    Stopped,
}

impl WaterChangeState {
    pub fn as_str(&self) -> &'static str {
        match self {
            WaterChangeState::Idle => "IDLE",
            WaterChangeState::PreCheck => "PRE_CHECK",
            WaterChangeState::Draining => "DRAINING",
            WaterChangeState::Filling => "FILLING",
            WaterChangeState::Verifying => "VERIFYING",
            WaterChangeState::Completed => "COMPLETED",
            WaterChangeState::Failed => "FAILED",
            WaterChangeState::Stopped => "STOPPED",
        }
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self,
            WaterChangeState::PreCheck
                | WaterChangeState::Draining
                | WaterChangeState::Filling
                | WaterChangeState::Verifying
        )
    }

    pub fn label_id(&self) -> &'static str {
        match self {
            WaterChangeState::Idle => "Siaga (IDLE)",
            WaterChangeState::PreCheck => "Pemeriksaan Awal",
            WaterChangeState::Draining => "Menguras Air",
            WaterChangeState::Filling => "Mengisi Air Baru",
            WaterChangeState::Verifying => "Verifikasi Level",
            WaterChangeState::Completed => "Selesai",
            WaterChangeState::Failed => "Gagal",
            WaterChangeState::Stopped => "Dihentikan",
        }
    }
}

/// State mesin feeder otomatis
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FeedingRunState {
    #[default]
    Idle,
    Feeding,
    Completed,
    Failed,
}

impl FeedingRunState {
    pub fn as_str(&self) -> &'static str {
        match self {
            FeedingRunState::Idle => "IDLE",
            FeedingRunState::Feeding => "FEEDING",
            FeedingRunState::Completed => "COMPLETED",
            FeedingRunState::Failed => "FAILED",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub expires_at: DateTime<Utc>,
    pub user: UserProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStatusResponse {
    pub authenticated: bool,
    pub demo_auth_enabled: bool,
    pub user: Option<UserProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub device_type: String,
    pub mode: DeviceMode,
    pub connection_status: String,
    pub mqtt_status: String,
    pub firmware_version: Option<String>,
    pub last_seen: DateTime<Utc>,
    pub has_turbidity_sensor: bool,
    pub has_do_sensor: bool,
    pub has_leak_sensor: bool,
    pub has_feeder_actuator: bool,
    pub has_drain_pump: bool,
    pub has_fill_pump: bool,
    pub mqtt_verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DevicesResponse {
    pub devices: Vec<DeviceInfo>,
    pub channel_id: u64,
    pub poll_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorReading {
    pub id: i64,
    pub device_id: String,
    pub temperature: f64,
    pub ph: Option<f64>,
    pub tds: Option<f64>,
    pub soil_moisture: Option<f64>,
    pub weight: Option<f64>,
    pub servo_angle: Option<f64>,
    pub thingspeak_entry_id: Option<i64>,
    pub water_level: f64,
    pub turbidity: Option<f64>,
    pub dissolved_oxygen: Option<f64>,
    pub leak_detected: bool,
    pub sensor_error: bool,
    pub is_simulated: bool,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorHistoryResponse {
    pub period: String,
    pub is_simulated: bool,
    pub readings: Vec<SensorReading>,
}

/// Ringkasan puncak seluruh metrik untuk rentang bergulir 24h, 7d, atau 30d.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SensorSummaryResponse {
    pub period: String,
    pub from: DateTime<Utc>,
    pub to: DateTime<Utc>,
    /// Waktu pembacaan paling awal yang tersedia di dalam rentang.
    pub covered_from: Option<DateTime<Utc>>,
    /// False bila sebagian rentang belum sempat diambil dari ThingSpeak.
    pub complete: bool,
    pub metrics: Vec<MetricSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummary {
    pub metric: String,
    pub unit: String,
    pub max: Option<MetricExtreme>,
    pub min: Option<MetricExtreme>,
    pub avg: Option<f64>,
    pub count: u64,
    pub series: Vec<MetricBucket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricExtreme {
    pub value: f64,
    pub recorded_at: DateTime<Utc>,
}

/// Satu ember waktu WIB (per jam untuk 24h, per hari untuk 7d/30d).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricBucket {
    pub bucket_start: DateTime<Utc>,
    pub count: u64,
    pub max: Option<f64>,
    pub min: Option<f64>,
    pub avg: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemSettings {
    pub aquarium_name: String,
    pub aquarium_description: String,
    pub fish_count: i32,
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
    pub max_feedings_per_day: i32,
    pub feeding_cooldown_secs: i32,
    pub water_target_level: f64,
    pub water_change_percent: f64,
    pub water_safety_min: f64,
    pub water_safety_max: f64,
    pub water_max_duration_secs: i32,
    pub auto_feeding_enabled: bool,
    pub auto_water_change_enabled: bool,
    pub theme: String,
    pub reduce_motion: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSettingsRequest {
    pub aquarium_name: String,
    pub aquarium_description: String,
    pub fish_count: i32,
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
    pub max_feedings_per_day: i32,
    pub feeding_cooldown_secs: i32,
    pub water_target_level: f64,
    pub water_change_percent: f64,
    pub water_safety_min: f64,
    pub water_safety_max: f64,
    pub water_max_duration_secs: i32,
    pub auto_feeding_enabled: bool,
    pub auto_water_change_enabled: bool,
    pub theme: String,
    pub reduce_motion: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedingSchedule {
    pub id: String,
    pub device_id: String,
    pub label: String,
    pub time_hhmm: String,
    pub days: Vec<String>,
    pub portion_size: String,
    pub portion_grams: f64,
    pub enabled: bool,
    pub last_triggered_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertFeedingScheduleRequest {
    pub label: String,
    pub time_hhmm: String,
    pub days: Vec<String>,
    pub portion_size: String,
    pub portion_grams: f64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedingLog {
    pub id: String,
    pub command_id: String,
    pub device_id: String,
    pub portion_size: String,
    pub portion_grams: f64,
    pub status: String,
    pub source: String,
    pub is_simulated: bool,
    pub error_message: Option<String>,
    pub executed_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeedingStatusResponse {
    pub auto_enabled: bool,
    pub run_state: FeedingRunState,
    pub feeder_device_status: String,
    pub is_simulated: bool,
    pub today_count: i64,
    pub max_per_day: i32,
    pub cooldown_remaining_secs: i64,
    pub last_feeding: Option<FeedingLog>,
    pub next_schedule: Option<FeedingSchedule>,
    pub recent_logs: Vec<FeedingLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManualFeedRequest {
    pub command_id: String,
    pub portion_size: String,
    pub portion_grams: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToggleAutomationRequest {
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterChangeSchedule {
    pub id: String,
    pub device_id: String,
    pub label: String,
    pub time_hhmm: String,
    pub days: Vec<String>,
    pub target_change_percent: f64,
    pub target_level_percent: f64,
    pub enabled: bool,
    pub last_triggered_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertWaterChangeScheduleRequest {
    pub label: String,
    pub time_hhmm: String,
    pub days: Vec<String>,
    pub target_change_percent: f64,
    pub target_level_percent: f64,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterChangeLog {
    pub id: String,
    pub command_id: String,
    pub device_id: String,
    pub state: WaterChangeState,
    pub source: String,
    pub is_simulated: bool,
    pub initial_level: f64,
    pub final_level: Option<f64>,
    pub target_level: f64,
    pub target_change_percent: f64,
    pub duration_secs: Option<i64>,
    pub failure_reason: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaterChangeLiveStatus {
    pub auto_enabled: bool,
    pub state: WaterChangeState,
    pub progress_percent: f64,
    pub current_water_level: f64,
    pub target_water_level: f64,
    pub target_change_percent: f64,
    pub safety_min_level: f64,
    pub safety_max_level: f64,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub is_simulated: bool,
    pub active_command_id: Option<String>,
    pub status_message: String,
    pub last_water_change: Option<WaterChangeLog>,
    pub next_schedule: Option<WaterChangeSchedule>,
    pub recent_logs: Vec<WaterChangeLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartWaterChangeRequest {
    pub command_id: String,
    pub target_change_percent: Option<f64>,
    pub target_level: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StopWaterChangeRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationItem {
    pub id: String,
    pub device_id: String,
    pub severity: String, // info | warning | critical
    pub category: String,
    pub title: String,
    pub message: String,
    pub is_read: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotificationsResponse {
    pub unread_count: i64,
    pub items: Vec<NotificationItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityLogItem {
    pub id: String,
    pub device_id: String,
    pub category: String, // feeding | water_change | sensor_alert | device_status | system
    pub status: String,   // success | failed | warning | pending
    pub title: String,
    pub details: String,
    pub is_simulated: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardResponse {
    pub device: DeviceInfo,
    pub settings: SystemSettings,
    pub latest_sensor: Option<SensorReading>,
    pub feeding: FeedingStatusResponse,
    pub water_change: WaterChangeLiveStatus,
    pub unread_notifications: i64,
    pub recent_notifications: Vec<NotificationItem>,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
    pub mode: DeviceMode,
    pub database: String,
    pub server_time: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiErrorBody {
    pub error: String,
    pub code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub ok: bool,
    pub command_id: String,
    pub message: String,
    pub is_simulated: bool,
}

/// Objek dekorasi interaktif dalam Aquascape Studio
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AquascapeObject {
    pub id: String,
    pub object_type: String,
    pub category: String, // rocks | coral | driftwood | plants | decorations
    pub x: f64,           // normalized 0.04..0.96
    pub y: f64,           // normalized 0.16..0.94
    pub scale: f64,       // 0.45..2.1
    pub rotation: f64,    // degrees -180..180
    pub layer: String,    // background | midground | foreground
    pub flip_x: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AquascapeLayoutResponse {
    pub device_id: String,
    pub objects: Vec<AquascapeObject>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveAquascapeRequest {
    pub objects: Vec<AquascapeObject>,
}

/// Real-time WebSocket Event Envelope
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum WsEvent {
    SensorUpdate(SensorReading),
    DeviceStatus(DeviceInfo),
    FeedingStatus {
        run_state: FeedingRunState,
        is_simulated: bool,
        message: String,
        today_count: i64,
        last_feeding: Option<FeedingLog>,
    },
    WaterChangeStatus {
        state: WaterChangeState,
        progress_percent: f64,
        current_water_level: f64,
        target_water_level: f64,
        drain_pump_active: bool,
        fill_pump_active: bool,
        is_simulated: bool,
        message: String,
    },
    Notification(NotificationItem),
    SystemAlert {
        severity: String,
        title: String,
        message: String,
        timestamp: DateTime<Utc>,
    },
}
