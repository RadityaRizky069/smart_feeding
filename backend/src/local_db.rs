//! Local, channel-scoped copy of ThingSpeak readings. Never drives actuators.
use crate::device::thingspeak::{parse_feed, History, ThingSpeakAdapter};
use anyhow::{ensure, Context, Result};
use aquasense_shared::SensorReading;
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use futures_util::{stream, StreamExt, TryStreamExt};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    Row, SqlitePool,
};
use std::{path::Path, sync::Arc};

pub const FILE: &str = "database_local/aquasense.db";

#[derive(Clone)]
pub struct LocalDb {
    pool: SqlitePool,
    channel: i64,
    backfill_lock: Arc<tokio::sync::Mutex<()>>,
}

fn stamp(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Nanos, true)
}

pub fn wib(t: DateTime<Utc>) -> String {
    (t + Duration::hours(7))
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

impl LocalDb {
    pub async fn close(self) {
        self.pool.close().await;
    }

    pub async fn open(file: impl AsRef<Path>, channel: u64) -> Result<Self> {
        let file = file.as_ref();
        let memory = file == Path::new(":memory:");
        if let Some(dir) = file.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            tokio::fs::create_dir_all(dir).await?;
        }
        let options = SqliteConnectOptions::new()
            .filename(file)
            .in_memory(memory)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(std::time::Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(if memory { 1 } else { 4 })
            .connect_with(options)
            .await?;
        sqlx::raw_sql(include_str!("local_schema.sql"))
            .execute(&pool)
            .await?;
        Ok(Self {
            pool,
            channel: channel.try_into()?,
            backfill_lock: Arc::default(),
        })
    }

    // The checkpoint advances in the same transaction as the downloaded rows.
    // Live polling and manual date imports must never advance this cursor.
    pub async fn save(
        &self,
        rows: &[SensorReading],
        checkpoint: Option<DateTime<Utc>>,
    ) -> Result<u64> {
        let mut tx = self.pool.begin().await?;
        let mut inserted = 0;
        for row in rows {
            let Some(id) = row.thingspeak_entry_id else {
                continue;
            };
            inserted += sqlx::query(
                "INSERT INTO sensor_readings
                 (channel_id, thingspeak_entry_id, device_id, recorded_at, temperature, tds,
                  turbidity, water_level, soil_moisture, weight, servo_angle)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                 ON CONFLICT(channel_id, thingspeak_entry_id) DO NOTHING",
            )
            .bind(self.channel)
            .bind(id)
            .bind(&row.device_id)
            .bind(stamp(row.recorded_at))
            .bind(row.temperature)
            .bind(row.tds)
            .bind(row.turbidity)
            .bind(row.water_level)
            .bind(row.soil_moisture)
            .bind(row.weight)
            .bind(row.servo_angle)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        }
        if let Some(until) = checkpoint {
            sqlx::query("INSERT INTO sync_state(channel_id, synced_until) VALUES (?, ?)
                ON CONFLICT(channel_id) DO UPDATE SET synced_until = max(synced_until, excluded.synced_until)")
                .bind(self.channel).bind(stamp(until)).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(inserted)
    }

    pub async fn readings(&self, since: DateTime<Utc>, limit: i64) -> Result<Vec<SensorReading>> {
        let rows = sqlx::query(
            "SELECT * FROM sensor_readings
            WHERE channel_id = ? AND recorded_at >= ?
            ORDER BY recorded_at DESC, thingspeak_entry_id DESC LIMIT ?",
        )
        .bind(self.channel)
        .bind(stamp(since))
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        rows.into_iter()
            .rev()
            .map(|r| {
                let id = r.try_get("thingspeak_entry_id")?;
                Ok(SensorReading {
                    id,
                    thingspeak_entry_id: Some(id),
                    device_id: r.try_get("device_id")?,
                    recorded_at: r.try_get::<&str, _>("recorded_at")?.parse()?,
                    temperature: r.try_get("temperature")?,
                    tds: r.try_get("tds")?,
                    turbidity: r.try_get("turbidity")?,
                    water_level: r.try_get("water_level")?,
                    soil_moisture: r.try_get("soil_moisture")?,
                    weight: r.try_get("weight")?,
                    servo_angle: r.try_get("servo_angle")?,
                    ph: None,
                    dissolved_oxygen: None,
                    leak_detected: false,
                    sensor_error: false,
                    is_simulated: false,
                })
            })
            .collect()
    }

    pub async fn checkpoint(&self) -> Result<Option<DateTime<Utc>>> {
        let at: Option<String> =
            sqlx::query_scalar("SELECT synced_until FROM sync_state WHERE channel_id = ?")
                .bind(self.channel)
                .fetch_optional(&self.pool)
                .await?;
        Ok(at.map(|s| s.parse()).transpose()?)
    }

    pub async fn covers(&self, since: DateTime<Utc>) -> Result<bool> {
        if self.checkpoint().await?.is_none() {
            return Ok(false);
        }
        if since == DateTime::UNIX_EPOCH {
            return Ok(true);
        }
        Ok(sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM sensor_readings
            WHERE channel_id = ? AND (recorded_at <= ? OR thingspeak_entry_id = 1))",
        )
        .bind(self.channel)
        .bind(stamp(since))
        .fetch_one(&self.pool)
        .await?)
    }

    pub async fn earliest(&self) -> Result<Option<DateTime<Utc>>> {
        let at: Option<String> =
            sqlx::query_scalar("SELECT MIN(recorded_at) FROM sensor_readings WHERE channel_id = ?")
                .bind(self.channel)
                .fetch_one(&self.pool)
                .await?;
        Ok(at.map(|s| s.parse()).transpose()?)
    }

    pub async fn backfilled_from(&self) -> Result<Option<DateTime<Utc>>> {
        let at: Option<String> =
            sqlx::query_scalar("SELECT covered_from FROM backfill_state WHERE channel_id = ?")
                .bind(self.channel)
                .fetch_optional(&self.pool)
                .await?;
        Ok(at.map(|s| s.parse()).transpose()?)
    }

    async fn mark_backfilled_from(&self, at: DateTime<Utc>) -> Result<()> {
        sqlx::query(
            "INSERT INTO backfill_state(channel_id, covered_from) VALUES (?, ?)
             ON CONFLICT(channel_id) DO UPDATE SET covered_from = min(covered_from, excluded.covered_from)",
        )
        .bind(self.channel)
        .bind(stamp(at))
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    /// Menarik riwayat lama yang belum ada di arsip lokal, potongan 1 hari dari yang terbaru.
    /// Baris disimpan tanpa menggeser checkpoint sinkronisasi agar celah terbaru tetap diambil `sync`.
    pub async fn backfill(&self, cloud: &ThingSpeakAdapter, from: DateTime<Utc>) -> Result<u64> {
        let _guard = self.backfill_lock.lock().await;
        let mut cursor = match self.backfilled_from().await? {
            Some(at) => at,
            None => {
                let checkpoint = self.checkpoint().await?;
                let at = if checkpoint.is_some() {
                    self.earliest()
                        .await?
                        .or(checkpoint)
                        .unwrap_or_else(Utc::now)
                } else {
                    Utc::now()
                };
                self.mark_backfilled_from(at).await?;
                at
            }
        };
        if cursor <= from {
            return Ok(0);
        }
        let mut slices = Vec::new();
        while cursor > from {
            let start = (cursor - Duration::days(1)).max(from);
            slices.push((start, cursor));
            cursor = start;
        }
        let mut inserted = 0;
        let mut batches = stream::iter(slices)
            .map(|(start, end)| {
                let cloud = cloud.clone();
                async move {
                    let bytes = cloud.history(&wib(start), &wib(end), false).await?;
                    let batch: History = serde_json::from_slice(&bytes)
                        .context("Riwayat ThingSpeak tidak valid.")?;
                    if batch.feeds.len() >= 8000 {
                        tracing::warn!(
                            slice = %wib(start),
                            "Backfill menyentuh batas 8.000 entri; sebagian entri hari itu mungkin terlewat"
                        );
                    }
                    let rows: Vec<_> = batch.feeds.iter().filter_map(parse_feed).collect();
                    Ok::<_, anyhow::Error>((start, rows))
                }
            })
            .buffered(3);
        while let Some((start, rows)) = batches.try_next().await? {
            inserted += self.save(&rows, None).await?;
            self.mark_backfilled_from(start).await?;
        }
        Ok(inserted)
    }

    pub async fn sync(&self, cloud: &ThingSpeakAdapter) -> Result<u64> {
        let end = Utc::now();
        let Some(last) = self.checkpoint().await? else {
            let batch = cloud.last_entries("8000").await?;
            let rows: Vec<_> = batch.feeds.iter().filter_map(parse_feed).collect();
            return self.save(&rows, Some(end)).await;
        };
        // Overlap for delayed uploads and inclusive ThingSpeak timestamps.
        let mut from = last.min(end) - Duration::minutes(3);
        let mut inserted = 0;
        while from < end {
            let to = (from + Duration::days(1)).min(end);
            let bytes = cloud.history(&wib(from), &wib(to), false).await?;
            let batch: History = serde_json::from_slice(&bytes)?;
            ensure!(
                batch.feeds.len() < 8000,
                "Sinkronisasi mencapai batas 8.000 entri"
            );
            let rows: Vec<_> = batch.feeds.iter().filter_map(parse_feed).collect();
            inserted += self.save(&rows, Some(to)).await?;
            from = to;
        }
        Ok(inserted)
    }
}
