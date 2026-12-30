use crate::{app::AppState, DEFAULT_DEVICE_ID};
use aquasense_shared::{ActivityLogItem, NotificationItem, SensorReading, WsEvent};
use chrono::{Duration, Utc};
use uuid::Uuid;

impl AppState {
    pub async fn notify(&self, category: &str, severity: &str, title: &str, message: &str) {
        let item = NotificationItem {
            id: Uuid::new_v4().to_string(),
            device_id: DEFAULT_DEVICE_ID.into(),
            severity: severity.into(),
            category: category.into(),
            title: title.into(),
            message: message.into(),
            is_read: false,
            created_at: Utc::now(),
        };
        let mut runtime = self.runtime.write().await;
        runtime.logs.insert(
            0,
            ActivityLogItem {
                id: item.id.clone(),
                device_id: item.device_id.clone(),
                category: item.category.clone(),
                status: match severity {
                    "critical" => "failed",
                    "warning" => "warning",
                    _ => "success",
                }
                .into(),
                title: item.title.clone(),
                details: item.message.clone(),
                is_simulated: false,
                created_at: item.created_at,
            },
        );
        runtime.logs.truncate(120);
        runtime.notifications.insert(0, item.clone());
        runtime.notifications.truncate(80);
        self.ws_hub.broadcast(WsEvent::Notification(item));
    }

    pub async fn evaluate_sensor_alerts(&self, sample: &SensorReading) {
        let settings = self.prefs.read().await.settings.clone();
        for (key, title, v, min, max, unit) in [
            (
                "temp",
                "Suhu air",
                sample.temperature,
                settings.temp_min,
                settings.temp_max,
                "°C",
            ),
            (
                "water",
                "Level air",
                sample.water_level,
                settings.water_level_min,
                settings.water_level_max,
                "%",
            ),
        ] {
            if (min..=max).contains(&v) {
                continue;
            }
            let mut rt = self.runtime.write().await;
            let now = Utc::now();
            if rt
                .last_alert
                .get(key)
                .is_some_and(|last| now - *last < Duration::minutes(5))
            {
                continue;
            }
            rt.last_alert.insert(key, now);
            drop(rt);
            self.notify(
                "sensor_alert",
                "warning",
                title,
                &format!("{v:.1} {unit} di luar rentang {min}–{max} {unit}."),
            )
            .await;
        }
    }
}
