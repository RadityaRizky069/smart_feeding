use std::env;

#[derive(Clone)]
pub struct ThingSpeakConfig {
    pub channel_id: u64,
    pub read_key: String,
    pub write_key: String,
    pub timezone: String,
    pub poll_interval_secs: u64,
}

impl ThingSpeakConfig {
    fn from_env() -> Self {
        let value = |key| env::var(key).unwrap_or_default().trim().to_owned();
        Self {
            channel_id: env::var("THINGSPEAK_CHANNEL_ID")
                .map(|v| v.trim().parse().unwrap_or(0))
                .unwrap_or(3627656),
            read_key: value("THINGSPEAK_READ_API_KEY"),
            write_key: value("THINGSPEAK_WRITE_API_KEY"),
            timezone: env::var("THINGSPEAK_TIMEZONE").unwrap_or_else(|_| "Asia/Jakarta".into()),
            poll_interval_secs: value("THINGSPEAK_POLL_INTERVAL_SECS")
                .parse()
                .ok()
                .filter(|n| *n > 0)
                .unwrap_or(20),
        }
    }

    pub fn configured(&self) -> bool {
        self.channel_id > 0 && !self.read_key.is_empty()
    }
}

#[derive(Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub static_dir: String,
    pub demo_auth_enabled: bool,
    pub demo_username: String,
    pub demo_password: String,
    pub session_ttl_hours: i64,
    pub thingspeak: ThingSpeakConfig,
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

        Self {
            host,
            port,
            static_dir,
            demo_auth_enabled,
            demo_username,
            demo_password,
            session_ttl_hours,
            thingspeak: ThingSpeakConfig::from_env(),
        }
    }
}
