use crate::websocket::WsHub;
use aquasense_shared::{NotificationItem, SensorReading, SystemSettings, WsEvent};
use chrono::{DateTime, Duration, Utc};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Clone)]
pub struct NotificationService {
    last_alert_by_key: Arc<Mutex<HashMap<String, DateTime<Utc>>>>,
}

impl NotificationService {
    pub fn new() -> Self {
        Self {
            last_alert_by_key: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn create_notification(
        &self,
        pool: &SqlitePool,
        ws_hub: &WsHub,
        device_id: &str,
        severity: &str,
        category: &str,
        title: &str,
        message: &str,
    ) -> anyhow::Result<NotificationItem> {
        let now = Utc::now();
        let item = NotificationItem {
            id: Uuid::new_v4().to_string(),
            device_id: device_id.to_string(),
            severity: severity.to_string(),
            category: category.to_string(),
            title: title.to_string(),
            message: message.to_string(),
            is_read: false,
            created_at: now,
        };

        sqlx::query(
            r#"
            INSERT INTO notifications (id, device_id, severity, category, title, message, is_read, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7)
            "#,
        )
        .bind(&item.id)
        .bind(&item.device_id)
        .bind(&item.severity)
        .bind(&item.category)
        .bind(&item.title)
        .bind(&item.message)
        .bind(now.to_rfc3339())
        .execute(pool)
        .await?;

        ws_hub.broadcast(WsEvent::Notification(item.clone()));
        Ok(item)
    }

    pub async fn record_activity(
        &self,
        pool: &SqlitePool,
        device_id: &str,
        category: &str,
        status: &str,
        title: &str,
        details: &str,
        is_simulated: bool,
    ) -> anyhow::Result<()> {
        sqlx::query(
            r#"
            INSERT INTO activity_logs (id, device_id, category, status, title, details, is_simulated, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(device_id)
        .bind(category)
        .bind(status)
        .bind(title)
        .bind(details)
        .bind(if is_simulated { 1 } else { 0 })
        .bind(Utc::now().to_rfc3339())
        .execute(pool)
        .await?;
        Ok(())
    }

    /// Evaluasi pembacaan sensor terhadap ambang batas konfigurasi, dengan anti-spam cooldown 5 menit.
    pub async fn evaluate_sensor_alerts(
        &self,
        pool: &SqlitePool,
        ws_hub: &WsHub,
        reading: &SensorReading,
        settings: &SystemSettings,
        water_change_active: bool,
    ) {
        let mut alerts: Vec<(&str, &str, String, String)> = Vec::new();
        let sim_tag = if reading.is_simulated {
            " [SIMULASI]"
        } else {
            ""
        };

        if reading.sensor_error {
            alerts.push((
                "sensor_error",
                "critical",
                format!("Kesalahan Sensor Terdeteksi{}", sim_tag),
                "Sensor utama melaporkan kondisi error. Periksa koneksi probe.".to_string(),
            ));
        }

        if reading.leak_detected {
            alerts.push((
                "leak_detected",
                "critical",
                format!("Indikasi Kebocoran Air!{}", sim_tag),
                "Sensor mendeteksi kelembapan berlebih di area luar akuarium.".to_string(),
            ));
        }

        if reading.temperature < settings.temp_min || reading.temperature > settings.temp_max {
            alerts.push((
                "temp_threshold",
                "warning",
                format!("Suhu Air Di Luar Batas{}", sim_tag),
                format!(
                    "Suhu terukur {:.1}°C berada di luar batas konfigurasi ({:.1}°C – {:.1}°C).",
                    reading.temperature, settings.temp_min, settings.temp_max
                ),
            ));
        }

        if reading.ph < settings.ph_min || reading.ph > settings.ph_max {
            alerts.push((
                "ph_threshold",
                "warning",
                format!("Level pH Di Luar Rentang{}", sim_tag),
                format!(
                    "Nilai pH {:.2} berada di luar rentang konfigurasi ({:.1} – {:.1}).",
                    reading.ph, settings.ph_min, settings.ph_max
                ),
            ));
        }

        if !water_change_active {
            if reading.water_level < settings.water_level_min {
                alerts.push((
                    "water_low",
                    "warning",
                    format!("Level Air Rendah{}", sim_tag),
                    format!(
                        "Level air {:.1}% lebih rendah dari batas minimum ({:.0}%).",
                        reading.water_level, settings.water_level_min
                    ),
                ));
            } else if reading.water_level > settings.water_level_max {
                alerts.push((
                    "water_high",
                    "critical",
                    format!("Level Air Terlalu Tinggi{}", sim_tag),
                    format!(
                        "Level air {:.1}% melebihi batas maksimum ({:.0}%).",
                        reading.water_level, settings.water_level_max
                    ),
                ));
            }
        }

        let now = Utc::now();
        for (key, severity, title, message) in alerts {
            let should_emit = {
                let mut map = self.last_alert_by_key.lock().await;
                let allow = map
                    .get(key)
                    .map(|last| now - *last > Duration::minutes(5))
                    .unwrap_or(true);
                if allow {
                    map.insert(key.to_string(), now);
                }
                allow
            };

            if should_emit {
                let _ = self
                    .create_notification(
                        pool,
                        ws_hub,
                        &reading.device_id,
                        severity,
                        "sensor_alert",
                        &title,
                        &message,
                    )
                    .await;
                let _ = self
                    .record_activity(
                        pool,
                        &reading.device_id,
                        "sensor_alert",
                        if severity == "critical" {
                            "failed"
                        } else {
                            "warning"
                        },
                        &title,
                        &message,
                        reading.is_simulated,
                    )
                    .await;
                ws_hub.broadcast(WsEvent::SystemAlert {
                    severity: severity.to_string(),
                    title,
                    message,
                    timestamp: now,
                });
            }
        }
    }
}
