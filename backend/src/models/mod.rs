use crate::{
    error::{AppError, AppResult},
    DEFAULT_DEVICE_ID,
};
use aquasense_shared::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
use tokio::sync::RwLock;

/// Preferences and actuator interlocks remain separate from the telemetry archive.
#[derive(Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub settings: SystemSettings,
    pub schedules: Vec<FeedingSchedule>,
    pub layout: AquascapeLayoutResponse,
    #[serde(default)]
    pub last_attempt: Option<DateTime<Utc>>,
    #[serde(default)]
    pub last_feed: Option<DateTime<Utc>>,
    #[serde(default)]
    pub daily_count: i64,
    #[serde(default)]
    pub recent_commands: Vec<String>,
}

impl Default for Preferences {
    fn default() -> Self {
        let defaults = [
            // Background flora
            (
                "aq-val-left",
                "vallisneria",
                "plants",
                0.13,
                0.85,
                1.05,
                0.0,
                "background",
                0,
            ),
            (
                "aq-rotala-left",
                "java_fern",
                "plants",
                0.29,
                0.82,
                0.92,
                -4.0,
                "background",
                0,
            ),
            (
                "aq-val-right",
                "vallisneria",
                "plants",
                0.86,
                0.86,
                1.0,
                0.0,
                "background",
                1,
            ),
            (
                "aq-fern-right",
                "java_fern",
                "plants",
                0.72,
                0.82,
                0.95,
                5.0,
                "background",
                1,
            ),
            // Midground hardscape (driftwood, Seiryu stones, Anubias)
            (
                "aq-wood-main",
                "spider_wood",
                "driftwood",
                0.30,
                0.72,
                1.12,
                0.0,
                "midground",
                0,
            ),
            (
                "aq-seiryu-left",
                "rock_cluster",
                "rocks",
                0.22,
                0.82,
                1.08,
                0.0,
                "midground",
                0,
            ),
            (
                "aq-seiryu-right",
                "seiryu_rock",
                "rocks",
                0.81,
                0.82,
                0.96,
                4.0,
                "midground",
                0,
            ),
            (
                "aq-anubias-left",
                "anubias",
                "plants",
                0.25,
                0.74,
                1.0,
                -6.0,
                "midground",
                0,
            ),
            (
                "aq-anubias-right",
                "anubias",
                "plants",
                0.78,
                0.77,
                0.88,
                8.0,
                "midground",
                1,
            ),
            // Foreground accents
            (
                "aq-grass-left",
                "hairgrass",
                "plants",
                0.14,
                0.89,
                1.0,
                0.0,
                "foreground",
                0,
            ),
            (
                "aq-grass-mid",
                "hairgrass",
                "plants",
                0.35,
                0.89,
                0.9,
                0.0,
                "foreground",
                0,
            ),
            (
                "aq-grass-right",
                "hairgrass",
                "plants",
                0.73,
                0.89,
                0.95,
                0.0,
                "foreground",
                1,
            ),
            (
                "aq-pebbles-center",
                "pebble_path",
                "decorations",
                0.52,
                0.90,
                1.0,
                0.0,
                "foreground",
                0,
            ),
        ];

        let objects = defaults
            .into_iter()
            .map(
                |(id, kind, category, x, y, scale, rotation, layer, flip)| AquascapeObject {
                    id: id.into(),
                    object_type: kind.into(),
                    category: category.into(),
                    x,
                    y,
                    scale,
                    rotation,
                    layer: layer.into(),
                    flip_x: flip != 0,
                },
            )
            .collect();
        Self {
            settings: SystemSettings {
                aquarium_name: "AquaSense".into(),
                aquarium_description: "Akuarium ESP32".into(),
                fish_count: 0,
                timezone: "Asia/Jakarta".into(),
                date_format: "DD/MM/YYYY HH:mm".into(),
                temp_min: 25.,
                temp_max: 29.,
                ph_min: 6.5,
                ph_max: 7.8,
                water_level_min: 70.,
                water_level_max: 95.,
                default_feeding_portion: "sedang".into(),
                default_feeding_grams: 3.5,
                max_feedings_per_day: 6,
                feeding_cooldown_secs: 30,
                water_target_level: 88.,
                water_change_percent: 25.,
                water_safety_min: 45.,
                water_safety_max: 95.,
                water_max_duration_secs: 180,
                auto_feeding_enabled: false,
                auto_water_change_enabled: false,
                theme: "dark".into(),
                reduce_motion: false,
                updated_at: Utc::now(),
            },
            layout: AquascapeLayoutResponse {
                device_id: DEFAULT_DEVICE_ID.into(),
                objects,
                updated_at: Utc::now(),
            },
            schedules: vec![],
            last_attempt: None,
            last_feed: None,
            daily_count: 0,
            recent_commands: vec![],
        }
    }
}

pub struct ConfigFile {
    path: PathBuf,
    value: RwLock<Preferences>,
}

impl ConfigFile {
    #[cfg(test)]
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub async fn load(path: impl AsRef<Path>) -> anyhow::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let prefs = match tokio::fs::read(&path).await {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
            Err(e) => return Err(e.into()),
        };
        Ok(Self {
            path,
            value: RwLock::new(prefs),
        })
    }

    pub async fn read(&self) -> tokio::sync::RwLockReadGuard<'_, Preferences> {
        self.value.read().await
    }

    pub async fn update<T>(
        &self,
        change: impl FnOnce(&mut Preferences) -> AppResult<T>,
    ) -> AppResult<T> {
        let mut current = self.value.write().await;
        let mut next = current.clone();
        let result = change(&mut next)?;
        let bytes = serde_json::to_vec_pretty(&next)
            .map_err(|_| AppError::Internal("Konfigurasi tidak valid.".into()))?;
        let temp = self.path.with_extension("json.tmp");
        let save = async {
            if let Some(parent) = self.path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            tokio::fs::write(&temp, bytes).await?;
            tokio::fs::rename(temp, &self.path).await
        };
        save.await.map_err(|_| {
            AppError::Internal("Tidak dapat menyimpan konfigurasi AquaSense.".into())
        })?;
        *current = next;
        Ok(result)
    }
}

#[derive(Default)]
pub struct Runtime {
    pub sessions: HashMap<String, DateTime<Utc>>,
    pub notifications: Vec<NotificationItem>,
    pub logs: Vec<ActivityLogItem>,
    pub feeding_logs: Vec<FeedingLog>,
    pub last_alert: HashMap<&'static str, DateTime<Utc>>,
    pub online: bool,
}
