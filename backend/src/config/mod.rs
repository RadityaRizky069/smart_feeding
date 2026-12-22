use aquasense_shared::{DeviceMode, MqttPublicConfig};
use std::env;

#[derive(Debug, Clone)]
pub struct MqttConfig {
    pub broker_host: String,
    pub broker_port: u16,
    pub client_id: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub topic_prefix: String,
    /// Berapa lama backend menunggu ack perangkat. `0` = tanpa konfirmasi.
    pub ack_timeout_ms: u64,
    /// Simulator perangkat virtual (virtual ESP32) ikut terhubung ke broker saat boot.
    pub device_sim_enabled: bool,
}

impl MqttConfig {
    pub fn to_public(&self, verified: bool, status: &str) -> MqttPublicConfig {
        let credentials_configured = self
            .username
            .as_deref()
            .map(|u| !u.trim().is_empty())
            .unwrap_or(false);
        MqttPublicConfig {
            broker_host: self.broker_host.clone(),
            broker_port: self.broker_port,
            client_id: self.client_id.clone(),
            topic_prefix: self.topic_prefix.clone(),
            credentials_configured,
            verified,
            status: status.to_string(),
            notice: "Kredensial MQTT hanya disimpan di environment variable server dan tidak pernah dikirim ke browser.".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub static_dir: String,
    pub database_url: String,
    pub demo_auth_enabled: bool,
    pub demo_username: String,
    pub demo_password: String,
    pub session_ttl_hours: i64,
    pub initial_mode: DeviceMode,
    pub mqtt: MqttConfig,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let _ = dotenvy::dotenv();

        let host = env::var("AQUASENSE_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("AQUASENSE_PORT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8080);
        let static_dir = env::var("AQUASENSE_STATIC_DIR").unwrap_or_else(|_| "dist".to_string());
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/aquasense.db?mode=rwc".to_string());

        let demo_auth_enabled = env::var("AQUASENSE_DEMO_AUTH_ENABLED")
            .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(true);
        let demo_username =
            env::var("AQUASENSE_DEMO_USERNAME").unwrap_or_else(|_| "admin".to_string());
        let demo_password = env::var("AQUASENSE_DEMO_PASSWORD")
            .unwrap_or_else(|_| "aquasense-demo-2026".to_string());
        let session_ttl_hours = env::var("AQUASENSE_SESSION_TTL_HOURS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(24);

        let initial_mode = env::var("AQUASENSE_INITIAL_MODE")
            .map(|m| DeviceMode::from_str_lossy(&m))
            .unwrap_or(DeviceMode::Simulation);

        let mqtt = MqttConfig {
            broker_host: env::var("MQTT_BROKER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            broker_port: env::var("MQTT_BROKER_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1883),
            client_id: env::var("MQTT_CLIENT_ID")
                .unwrap_or_else(|_| "aquasense-hub-01".to_string()),
            username: env::var("MQTT_USERNAME")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            password: env::var("MQTT_PASSWORD")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            topic_prefix: env::var("MQTT_TOPIC_PREFIX")
                .unwrap_or_else(|_| "aquasense/devices".to_string()),
            ack_timeout_ms: env::var("MQTT_ACK_TIMEOUT_MS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(3000),
            device_sim_enabled: env::var("MQTT_DEVICE_SIM_ENABLED")
                .map(|v| matches!(v.to_lowercase().as_str(), "1" | "true" | "yes"))
                .unwrap_or(false),
        };

        Self {
            host,
            port,
            static_dir,
            database_url,
            demo_auth_enabled,
            demo_username,
            demo_password,
            session_ttl_hours,
            initial_mode,
            mqtt,
        }
    }
}
