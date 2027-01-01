use super::{ActuatorAck, DeviceAdapter, DeviceHealth, DeviceTelemetry};
use crate::automation::safety::MAX_SENSOR_FRESHNESS_SECS;
use crate::config::ThingSpeakConfig;
use crate::DEFAULT_DEVICE_ID;
use anyhow::{bail, ensure, Context, Result};
use aquasense_shared::DeviceMode;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::VecDeque, sync::Arc, time::Duration};
use tokio::{
    sync::{Mutex, RwLock},
    time::Instant,
};

pub const WRITE_INTERVAL: u64 = 16;

#[derive(Debug, thiserror::Error)]
#[error("Batas ThingSpeak 15 detik per penulisan channel. Coba lagi dalam {0} detik.")]
pub struct RateLimit(pub u64);

#[derive(Deserialize)]
pub struct History {
    pub feeds: Vec<Value>,
}

// ThingSpeak returns numeric strings, nulls and sometimes numbers.
fn number(v: &Value) -> Option<f64> {
    v.as_f64()
        .or_else(|| v.as_str()?.trim().parse().ok())
        .filter(|n| n.is_finite())
}

pub fn parse_feed(row: &Value) -> Option<DeviceTelemetry> {
    // A write to field7 alone is a command, never a fresh water measurement.
    let temperature = number(&row["field1"])?;
    let water_level = number(&row["field4"]).filter(|v| (0.0..=100.0).contains(v))?;
    let entry = row["entry_id"].as_i64().filter(|id| *id > 0)?;
    let recorded_at = DateTime::parse_from_rfc3339(row["created_at"].as_str()?)
        .ok()?
        .with_timezone(&Utc);
    if recorded_at > Utc::now() + chrono::Duration::seconds(5) {
        return None;
    }
    Some(DeviceTelemetry {
        id: entry,
        device_id: DEFAULT_DEVICE_ID.into(),
        recorded_at,
        thingspeak_entry_id: Some(entry),
        temperature,
        tds: number(&row["field2"]),
        turbidity: number(&row["field3"]),
        water_level,
        soil_moisture: number(&row["field5"]),
        weight: number(&row["field6"]),
        servo_angle: number(&row["field7"]).filter(|v| (0.0..=180.0).contains(v)),
        ph: None,
        dissolved_oxygen: None,
        leak_detected: false,
        sensor_error: false,
        is_simulated: false,
    })
}

#[derive(Clone)]
pub struct ThingSpeakAdapter {
    config: ThingSpeakConfig,
    client: reqwest::Client,
    base: String,
    last_write: Arc<Mutex<Option<Instant>>>,
    recent: Arc<RwLock<VecDeque<DeviceTelemetry>>>,
}

impl ThingSpeakAdapter {
    pub fn new(config: ThingSpeakConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("Inisialisasi HTTP ThingSpeak");
        Self {
            config,
            client,
            base: "https://api.thingspeak.com".into(),
            last_write: Arc::default(),
            recent: Arc::default(),
        }
    }

    // Never propagate reqwest errors or upstream bodies: URLs contain credentials.
    async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Vec<u8>> {
        let res = self
            .client
            .get(format!("{}{path}", self.base))
            .query(query)
            .send()
            .await
            .map_err(|_| anyhow::anyhow!("Tidak dapat terhubung ke ThingSpeak."))?;
        if res.status().as_u16() == 429 {
            return Err(RateLimit(WRITE_INTERVAL).into());
        }
        ensure!(
            res.status().is_success(),
            "HTTP {} dari ThingSpeak.",
            res.status().as_u16()
        );
        let bytes = res
            .bytes()
            .await
            .map_err(|_| anyhow::anyhow!("Respons ThingSpeak tidak lengkap."))?;
        Ok(bytes.to_vec())
    }

    fn channel_path(&self, suffix: &str) -> String {
        format!("/channels/{}/feeds{suffix}", self.config.channel_id)
    }

    pub async fn last_entries(&self, count: &str) -> Result<History> {
        let bytes = self
            .get(
                &self.channel_path(".json"),
                &[
                    ("api_key", &self.config.read_key),
                    ("timezone", &self.config.timezone),
                    ("results", count),
                ],
            )
            .await?;
        serde_json::from_slice(&bytes).context("Riwayat ThingSpeak tidak valid.")
    }

    pub async fn history(&self, start: &str, end: &str, csv: bool) -> Result<Vec<u8>> {
        ensure!(
            !self.config.read_key.is_empty(),
            "Kunci baca ThingSpeak belum diatur."
        );
        let path = self.channel_path(if csv { ".csv" } else { ".json" });
        let data = self
            .get(
                &path,
                &[
                    ("api_key", &self.config.read_key),
                    ("timezone", &self.config.timezone),
                    ("start", start),
                    ("end", end),
                    ("results", "8000"),
                ],
            )
            .await?;
        if csv {
            ensure!(
                data.starts_with(b"created_at,") || data.starts_with(b"\"created_at\","),
                "CSV ThingSpeak tidak valid."
            );
            for key in [&self.config.read_key, &self.config.write_key] {
                ensure!(
                    key.is_empty() || !data.windows(key.len()).any(|s| s == key.as_bytes()),
                    "CSV mengandung kredensial."
                );
            }
        }
        Ok(data)
    }

    pub async fn latest(&self) -> Option<DeviceTelemetry> {
        self.recent.read().await.back().cloned()
    }

    pub async fn recent(&self) -> Vec<DeviceTelemetry> {
        self.recent.read().await.iter().cloned().collect()
    }

    pub async fn observe(&self, reading: &DeviceTelemetry) -> bool {
        let mut recent = self.recent.write().await;
        if recent.iter().any(|old| old.id == reading.id)
            || recent
                .back()
                .is_some_and(|old| (old.recorded_at, old.id) >= (reading.recorded_at, reading.id))
        {
            return false;
        }
        // Bridge cached history and reconnects without persisting telemetry.
        if recent.len() == 48 {
            recent.pop_front();
        }
        recent.push_back(reading.clone());
        true
    }
}

#[async_trait]
impl DeviceAdapter for ThingSpeakAdapter {
    async fn read_telemetry(&self) -> Result<DeviceTelemetry> {
        ensure!(
            !self.config.read_key.is_empty(),
            "Kunci baca ThingSpeak belum diatur."
        );
        let data = self
            .get(
                &self.channel_path("/last.json"),
                &[
                    ("api_key", &self.config.read_key),
                    ("timezone", &self.config.timezone),
                ],
            )
            .await?;
        let row: Value = serde_json::from_slice(&data).context("JSON ThingSpeak tidak valid")?;
        if let Some(sample) = parse_feed(&row) {
            return Ok(sample);
        }
        // The newest entry may only contain a servo command, including on a cold start.
        self.last_entries("10")
            .await?
            .feeds
            .iter()
            .rev()
            .find_map(parse_feed)
            .context("Belum ada sampel suhu dan level air yang valid.")
    }

    async fn execute_feeding(&self, command_id: &str, _portion_grams: f64) -> Result<ActuatorAck> {
        ensure!(
            !self.config.write_key.is_empty(),
            "Kunci tulis ThingSpeak belum diatur."
        );
        let mut last = self.last_write.lock().await;
        if let Some(elapsed) = last.map(|t| t.elapsed().as_secs()) {
            if elapsed < WRITE_INTERVAL {
                return Err(RateLimit(WRITE_INTERVAL - elapsed).into());
            }
        }
        // Reserve before I/O, even on timeout or cancellation. Never retry a servo command.
        *last = Some(Instant::now());
        let result = self
            .get(
                "/update",
                &[("api_key", &self.config.write_key), ("field7", "90")],
            )
            .await;
        *last = Some(Instant::now());
        let body = result?;
        match std::str::from_utf8(&body)
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
        {
            Some(0) => Err(RateLimit(WRITE_INTERVAL).into()),
            Some(_) => Ok(ActuatorAck {
                command_id: command_id.into(),
                accepted: true,
                is_simulated: false,
                message:
                    "ThingSpeak menerima perintah servo 90°. Gerakan ESP32 belum terkonfirmasi."
                        .into(),
            }),
            None => bail!("ThingSpeak tidak mengonfirmasi perintah servo."),
        }
    }

    async fn health(&self) -> DeviceHealth {
        let sample = self.recent.read().await.back().map(|s| s.recorded_at);
        let online = sample.is_some_and(|t| {
            Utc::now() - t <= chrono::Duration::seconds(MAX_SENSOR_FRESHNESS_SECS)
        });
        DeviceHealth {
            online,
            mode: self.mode(),
            mqtt_status: "standby".into(),
            feeder_ready: online && self.config.configured() && !self.config.write_key.is_empty(),
            drain_pump_ready: false,
            fill_pump_ready: false,
            drain_pump_active: false,
            fill_pump_active: false,
            last_seen: sample.unwrap_or(DateTime::UNIX_EPOCH),
        }
    }

    fn mode(&self) -> DeviceMode {
        DeviceMode::ThingSpeak
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::Query, routing::get, Json, Router};
    use serde_json::json;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn sample() -> Value {
        json!({"entry_id": 72, "created_at": Utc::now().to_rfc3339(),
            "field1":"27.5","field2":" 213 ", "field3":6.5, "field4":"86",
            "field5":"52", "field6":"340.8", "field7":"90"})
    }

    #[test]
    fn maps_numbers_nulls_wib_and_rejects_command_only_rows() {
        let mut row = sample();
        row["created_at"] = json!("2024-03-02T09:00:00+07:00");
        let t = parse_feed(&row).unwrap();
        assert_eq!(t.recorded_at.to_rfc3339(), "2024-03-02T02:00:00+00:00");
        assert_eq!((t.temperature, t.water_level), (27.5, 86.0));
        assert_eq!(
            (t.tds, t.turbidity, t.soil_moisture, t.weight, t.servo_angle),
            (Some(213.0), Some(6.5), Some(52.0), Some(340.8), Some(90.0))
        );
        assert!(t.ph.is_none() && t.dissolved_oxygen.is_none());
        row["field2"] = json!("NaN");
        row["field7"] = json!(181);
        let t = parse_feed(&row).unwrap();
        assert!(t.tds.is_none() && t.servo_angle.is_none());
        assert!(
            parse_feed(&json!({"entry_id":73,"created_at":Utc::now(),"field7":"90"})).is_none()
        );
    }

    async fn mock(router: Router) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        format!("http://{addr}")
    }

    fn config() -> ThingSpeakConfig {
        ThingSpeakConfig {
            channel_id: 123,
            read_key: "read-test".into(),
            write_key: "write-test".into(),
            timezone: "Asia/Jakarta".into(),
            poll_interval_secs: 20,
        }
    }

    #[tokio::test]
    async fn update_checks_angle_zero_cooldown_and_redacts_errors() {
        let calls = Arc::new(AtomicUsize::new(0));
        let count = calls.clone();
        let mut adapter = ThingSpeakAdapter::new(config());
        adapter.base = mock(Router::new().route(
            "/update",
            get(move |Query(q): Query<HashMap<String, String>>| {
                let count = count.clone();
                async move {
                    assert_eq!(q["api_key"], "write-test");
                    assert_eq!(q["field7"], "90");
                    match count.fetch_add(1, Ordering::SeqCst) {
                        0 => "0\n",
                        1 => "8123",
                        _ => "bad response write-test",
                    }
                }
            }),
        ))
        .await;
        let err = adapter.execute_feeding("cmd1", 3.5).await.unwrap_err();
        assert!(err.is::<RateLimit>());
        assert!(adapter
            .clone()
            .execute_feeding("cmd2", 3.5)
            .await
            .unwrap_err()
            .is::<RateLimit>());
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        *adapter.last_write.lock().await = Some(Instant::now() - Duration::from_secs(16));
        assert!(adapter.execute_feeding("cmd3", 3.5).await.unwrap().accepted);
        *adapter.last_write.lock().await = None;
        let err = adapter.execute_feeding("cmd4", 3.5).await.unwrap_err();
        assert!(!err.to_string().contains("write-test"));
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    async fn isolated_state(server: Router) -> crate::app::AppState {
        let mut cfg = crate::config::AppConfig::from_env();
        cfg.thingspeak = config();
        let file = std::env::temp_dir().join(format!("aquasense-{}.json", uuid::Uuid::new_v4()));
        let local = crate::local_db::LocalDb::open(":memory:", cfg.thingspeak.channel_id)
            .await
            .unwrap();
        let mut state = crate::app::AppState::with_preferences(cfg, &file, Some(local))
            .await
            .unwrap();
        state.thingspeak.base = mock(server).await;
        state
    }

    #[tokio::test]
    async fn cloud_snapshot_and_history() {
        use crate::{
            automation::scheduler::poll_thingspeak,
            routes::sensors::{history, HistoryQuery},
        };
        use aquasense_shared::WsEvent;
        use axum::extract::State;
        let mut old = sample();
        old["entry_id"] = json!(71);
        old["created_at"] = json!(Utc::now() - chrono::Duration::minutes(5));
        let current = sample();
        let state = isolated_state(
            Router::new()
                .route(
                    "/channels/123/feeds/last.json",
                    get(|| async { Json(json!({"entry_id":73,"field7":"90"})) }),
                )
                .route(
                    "/channels/123/feeds.json",
                    get(move |Query(q): Query<HashMap<String, String>>| async move {
                        assert_eq!(q["api_key"], "read-test");
                        assert_eq!(q["timezone"], "Asia/Jakarta");
                        if q["results"] == "8000" {
                            assert!(q.contains_key("start") && q.contains_key("end"));
                        }
                        Json(json!({"feeds":[old,current,{"entry_id":73,"field7":"90"}]}))
                    }),
                ),
        )
        .await;
        let mut events = state.ws_hub.subscribe();
        assert!(state.thingspeak.latest().await.is_none());
        assert!(!state.prefs.read().await.settings.auto_feeding_enabled);
        poll_thingspeak(&state).await;
        assert!(
            matches!(events.try_recv(), Ok(WsEvent::DeviceStatus(d)) if d.connection_status=="online")
        );
        assert!(
            matches!(events.try_recv(), Ok(WsEvent::SensorUpdate(r)) if r.id==72 && r.tds==Some(213.0))
        );
        poll_thingspeak(&state).await;
        assert!(events.try_recv().is_err());
        let result = history(
            State(state.clone()),
            Query(HistoryQuery {
                period: Some("1h".into()),
            }),
        )
        .await
        .unwrap();
        assert_eq!(
            result.readings.iter().map(|r| r.id).collect::<Vec<_>>(),
            vec![71, 72]
        );
        let snapshot = crate::routes::dashboard::get_dashboard(State(state.clone()))
            .await
            .0;
        let wire = serde_json::to_string(&snapshot).unwrap();
        assert!(!wire.contains("read-test") && !wire.contains("write-test"));
        assert!(!state.prefs.path().exists());
        let _app = crate::app::build_router(state);
    }

    #[tokio::test]
    async fn recent_charts_keep_all_six_fields_when_device_is_offline() {
        use crate::routes::sensors::{history, HistoryQuery};
        use axum::extract::State;
        let state = isolated_state(Router::new().route(
            "/channels/123/feeds.json",
            get(|Query(q): Query<HashMap<String, String>>| async move {
                assert_eq!(q["results"], "60");
                assert_eq!(q["api_key"], "read-test");
                let mut feeds = Vec::new();
                for id in 1..=50 {
                    let mut row = sample();
                    row["entry_id"] = json!(id);
                    row["created_at"] = json!(
                        Utc::now() - chrono::Duration::days(9) + chrono::Duration::seconds(id * 20)
                    );
                    row["field2"] = json!("0");
                    row["field4"] = json!("0");
                    row["field6"] = json!("0");
                    feeds.push(row);
                }
                feeds.push(feeds.last().unwrap().clone());
                feeds.push(json!({"entry_id":51,"field7":"90","created_at":Utc::now()}));
                Json(json!({"feeds":feeds}))
            }),
        ))
        .await;
        let rows = history(
            State(state.clone()),
            Query(HistoryQuery {
                period: Some("recent".into()),
            }),
        )
        .await
        .unwrap()
        .0
        .readings;
        assert_eq!(rows.len(), 48);
        assert_eq!(rows[0].id, 3);
        let r = rows.last().unwrap();
        assert_eq!(r.id, 50);
        assert_eq!(
            (
                r.temperature,
                r.tds,
                r.turbidity,
                r.water_level,
                r.soil_moisture,
                r.weight
            ),
            (27.5, Some(0.), Some(6.5), 0., Some(52.), Some(0.))
        );
        assert!(!state.thingspeak.health().await.online);
    }

    #[tokio::test]
    async fn sqlite_recovers_gaps_without_replaying_telemetry_or_commands() {
        use crate::routes::sensors::{history, HistoryQuery};
        use axum::extract::State;
        let source = Router::new().route(
            "/channels/123/feeds.json",
            get(|Query(q): Query<HashMap<String, String>>| async move {
                assert_eq!(q["results"], "8000");
                let mut rows = vec![sample()];
                if q.contains_key("start") {
                    assert!(q.contains_key("end"));
                    let mut missed = sample();
                    missed["entry_id"] = json!(73);
                    missed["field6"] = json!(0);
                    missed["field2"] = Value::Null;
                    rows.push(missed);
                }
                rows.push(json!({"entry_id":74, "field7":"90", "created_at":Utc::now()}));
                Json(json!({"feeds":rows}))
            }),
        );
        let mut state = isolated_state(source).await;
        let db = state.local.as_ref().unwrap();
        let mut events = state.ws_hub.subscribe();
        assert_eq!(db.sync(&state.thingspeak).await.unwrap(), 1);
        let first_checkpoint = db.checkpoint().await.unwrap().unwrap();
        // A newer live sample can arrive before the missed one is recovered.
        let mut newest = sample();
        newest["entry_id"] = json!(75);
        newest["created_at"] = json!(Utc::now() + chrono::Duration::seconds(1));
        state.archive(&[parse_feed(&newest).unwrap()]).await;
        assert_eq!(db.checkpoint().await.unwrap(), Some(first_checkpoint));
        assert_eq!(db.sync(&state.thingspeak).await.unwrap(), 1);
        assert_eq!(db.sync(&state.thingspeak).await.unwrap(), 0);
        let cursor = db.checkpoint().await.unwrap();
        state.thingspeak.base = mock(Router::new()).await;
        assert!(db.sync(&state.thingspeak).await.is_err());
        assert_eq!(db.checkpoint().await.unwrap(), cursor);
        for period in ["recent", "1h"] {
            let rows = history(
                State(state.clone()),
                Query(HistoryQuery {
                    period: Some(period.into()),
                }),
            )
            .await
            .unwrap()
            .0
            .readings;
            assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [72, 73, 75]);
            assert_eq!(rows[1].weight, Some(0.0));
            assert!(rows[1].tds.is_none());
        }
        assert_eq!(state.display_sensor().await.unwrap().id, 75);
        assert_eq!(state.device().await.connection_status, "offline");
        assert!(!state.thingspeak.health().await.feeder_ready);
        assert!(events.try_recv().is_err());
    }

    #[tokio::test]
    async fn sqlite_reopens_from_disk_and_separates_channels() {
        use crate::local_db::LocalDb;
        let directory = std::env::temp_dir().join(format!("aqua-db-{}", uuid::Uuid::new_v4()));
        let file = directory.join("aquasense.db");
        let db = LocalDb::open(&file, 123).await.unwrap();
        let r = parse_feed(&sample()).unwrap();
        assert_eq!(db.save(std::slice::from_ref(&r), None).await.unwrap(), 1);
        db.close().await;
        let other = LocalDb::open(&file, 456).await.unwrap();
        assert!(other
            .readings(DateTime::UNIX_EPOCH, 48)
            .await
            .unwrap()
            .is_empty());
        assert_eq!(other.save(std::slice::from_ref(&r), None).await.unwrap(), 1);
        other.close().await;
        let db = LocalDb::open(&file, 123).await.unwrap();
        assert_eq!(db.save(std::slice::from_ref(&r), None).await.unwrap(), 0);
        let restored = db.readings(DateTime::UNIX_EPOCH, 48).await.unwrap();
        assert_eq!(serde_json::to_value(restored).unwrap(), json!([r]));
        db.close().await;
        // Windows can hold the SQLite worker's handle briefly after pool.close().
        for attempt in 0..=20 {
            match tokio::fs::remove_file(&file).await {
                Ok(()) => break,
                Err(e) if attempt < 20 && e.raw_os_error() == Some(32) => {
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
                Err(e) => panic!("Could not clean up test database: {e}"),
            }
        }
        tokio::fs::remove_dir(directory).await.unwrap();
    }

    #[tokio::test]
    async fn monitoring_does_not_need_write_access() {
        let mut cfg = config();
        cfg.write_key.clear();
        assert!(cfg.configured());
        let adapter = ThingSpeakAdapter::new(cfg);
        adapter.observe(&parse_feed(&sample()).unwrap()).await;
        let status = adapter.health().await;
        assert!(status.online);
        assert!(!status.feeder_ready);
    }

    #[tokio::test]
    async fn chart_advances_during_cached_history_and_recovers_missed_updates() {
        use crate::{
            automation::scheduler::poll_thingspeak,
            routes::sensors::{history, HistoryQuery},
        };
        use aquasense_shared::{chart_readings, chart_window, WsEvent};
        use axum::extract::State;

        let now = Utc::now();
        let history_calls = Arc::new(AtomicUsize::new(0));
        let calls = history_calls.clone();
        let polls = Arc::new(AtomicUsize::new(0));
        let state = isolated_state(
            Router::new()
                .route("/channels/123/feeds/last.json", get(move || {
                    let id = [1, 2, 2, 3, 1][polls.fetch_add(1, Ordering::SeqCst)];
                    async move {
                        Json(json!({"entry_id":id, "created_at":now - chrono::Duration::seconds((3-id)*20),
                            "field1":"27.5", "field2":200+id, "field4":"80"}))
                    }
                }))
                .route("/channels/123/feeds.json", get(move || {
                    calls.fetch_add(1, Ordering::SeqCst);
                    async move {
                        Json(json!({"feeds":[
                            {"entry_id":99,"created_at":now - chrono::Duration::minutes(11),"field1":24,"field4":80},
                            {"entry_id":1,"created_at":now - chrono::Duration::seconds(40),"field1":27.5,"field4":80}
                        ]}))
                    }
                })),
        ).await;
        let mut events = state.ws_hub.subscribe();
        let snapshot = || {
            history(
                State(state.clone()),
                Query(HistoryQuery {
                    period: Some("10m".into()),
                }),
            )
        };
        let mut points = snapshot().await.unwrap().0.readings;
        assert_eq!(points.len(), 1);
        for _ in 0..5 {
            poll_thingspeak(&state).await;
        }
        let mut updates = Vec::new();
        while let Ok(event) = events.try_recv() {
            let json = serde_json::to_string(&event).unwrap();
            if let WsEvent::SensorUpdate(row) = serde_json::from_str(&json).unwrap() {
                updates.push(row.id);
                points.push(row);
            }
        }
        assert_eq!(updates, [1, 2, 3]);
        let live = chart_readings(points, now - chart_window("10m").unwrap());
        assert_eq!(live.iter().map(|r| r.id).collect::<Vec<_>>(), [1, 2, 3]);
        assert_eq!(live.last().unwrap().tds, Some(203.0));
        let reconnect = snapshot().await.unwrap().0.readings;
        assert_eq!(
            reconnect.iter().map(|r| r.id).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert_eq!(history_calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn feeding_is_guarded_across_restarts_without_storing_telemetry() {
        use crate::{error::AppError, models::ConfigFile};
        let state = isolated_state(Router::new().route("/update", get(|| async { "816" }))).await;
        let request = |id: &str| aquasense_shared::ManualFeedRequest {
            command_id: id.into(),
            portion_size: "sedang".into(),
            portion_grams: 3.5,
        };
        assert!(matches!(
            state.feed(request("off"), None).await,
            Err(AppError::SafetyViolation(_))
        ));
        state
            .thingspeak
            .observe(&parse_feed(&sample()).unwrap())
            .await;
        let result = state.feed(request("one"), None).await.unwrap();
        assert!(result.ok && !result.is_simulated);
        let mut restarted = state.clone();
        restarted.prefs = Arc::new(ConfigFile::load(state.prefs.path()).await.unwrap());
        assert!(matches!(
            restarted.feed(request("one"), None).await,
            Err(AppError::Conflict(_))
        ));
        assert!(matches!(
            restarted.feed(request("two"), None).await,
            Err(AppError::RateLimited(_))
        ));
        assert_eq!(restarted.feeding_status().await.today_count, 1);
        let json = tokio::fs::read_to_string(state.prefs.path()).await.unwrap();
        assert!(
            !json.contains("thingspeak_entry_id")
                && !json.contains("write-test")
                && !json.contains("tds")
        );
        tokio::fs::remove_file(state.prefs.path()).await.unwrap();
    }

    #[tokio::test]
    async fn rejected_command_preserves_quota_and_session_can_be_revoked() {
        use crate::{error::AppError, services::auth::*};
        let state = isolated_state(Router::new().route("/update", get(|| async { "0" }))).await;
        let login = authenticate_user(
            &state,
            &state.config.demo_username,
            &state.config.demo_password,
            1,
        )
        .await
        .unwrap();
        assert!(validate_session_token(&state, &login.token)
            .await
            .unwrap()
            .is_some());
        revoke_session(&state, &login.token).await.unwrap();
        assert!(validate_session_token(&state, &login.token)
            .await
            .unwrap()
            .is_none());
        let mut stale = sample();
        stale["entry_id"] = json!(69);
        stale["created_at"] = json!(Utc::now() - chrono::Duration::seconds(61));
        state.thingspeak.observe(&parse_feed(&stale).unwrap()).await;
        assert!(!state.thingspeak.health().await.online);
        state
            .thingspeak
            .observe(&parse_feed(&sample()).unwrap())
            .await;
        let req = aquasense_shared::ManualFeedRequest {
            command_id: "rate".into(),
            portion_size: "sedang".into(),
            portion_grams: 3.5,
        };
        assert!(matches!(
            state.feed(req, None).await,
            Err(AppError::RateLimited(_))
        ));
        let status = state.feeding_status().await;
        assert_eq!(status.today_count, 0);
        assert!(status.cooldown_remaining_secs > 0);
        tokio::fs::remove_file(state.prefs.path()).await.unwrap();
    }

    #[tokio::test]
    async fn summary_backfills_missing_history_once_and_keeps_sync_checkpoint() {
        use crate::routes::sensors::{summary, SummaryQuery};
        use axum::extract::State;

        let now = Utc::now();
        let recent = parse_feed(&{
            let mut row = sample();
            row["entry_id"] = json!(100);
            row["created_at"] = json!(now - chrono::Duration::minutes(10));
            row["field1"] = json!("27.0");
            row
        })
        .unwrap();
        let old_at = now - chrono::Duration::days(3);
        let old = {
            let mut row = sample();
            row["entry_id"] = json!(90);
            row["created_at"] = json!(old_at);
            row["field1"] = json!("30.5");
            row["field2"] = Value::Null;
            row
        };
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let state = isolated_state(Router::new().route(
            "/channels/123/feeds.json",
            get(move |Query(q): Query<HashMap<String, String>>| {
                let counter = counter.clone();
                let old = old.clone();
                async move {
                    assert_eq!(q["results"], "8000");
                    assert!(q.contains_key("start") && q.contains_key("end"));
                    counter.fetch_add(1, Ordering::SeqCst);
                    Json(json!({"feeds": [old]}))
                }
            }),
        ))
        .await;
        let db = state.local.as_ref().unwrap();
        assert_eq!(db.save(&[recent.clone()], Some(now)).await.unwrap(), 1);
        let checkpoint = db.checkpoint().await.unwrap();

        let result = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("7d".into()),
            }),
        )
        .await
        .unwrap()
        .0;
        assert!(result.complete);
        assert_eq!(result.period, "7d");
        assert_eq!(calls.load(Ordering::SeqCst), 7);
        let temp = &result.metrics[0];
        assert_eq!(temp.max.as_ref().unwrap().value, 30.5);
        assert_eq!(temp.min.as_ref().unwrap().value, 27.0);
        assert_eq!(result.covered_from, Some(old_at));
        assert_eq!(db.checkpoint().await.unwrap(), checkpoint);
        assert!(db.backfilled_from().await.unwrap().unwrap() <= result.from);

        // Cache serves repeated views, and a shorter window inside the backfilled range hits no upstream.
        let again = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("7d".into()),
            }),
        )
        .await
        .unwrap()
        .0;
        assert_eq!(calls.load(Ordering::SeqCst), 7);
        assert_eq!(again.covered_from, result.covered_from);

        state.summary.clear().await;
        let day = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("24h".into()),
            }),
        )
        .await
        .unwrap()
        .0;
        assert!(day.complete);
        assert_eq!(calls.load(Ordering::SeqCst), 7);
        assert_eq!(day.metrics[0].max.as_ref().unwrap().value, 27.0);

        let err = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("1h".into()),
            }),
        )
        .await
        .unwrap_err();
        assert!(matches!(err, crate::error::AppError::BadRequest(_)));
    }

    #[tokio::test]
    async fn summary_falls_back_to_local_rows_when_upstream_fails() {
        use crate::routes::sensors::{summary, SummaryQuery};
        use axum::{extract::State, http::StatusCode};

        let now = Utc::now();
        let mut row = sample();
        row["entry_id"] = json!(40);
        row["created_at"] = json!(now - chrono::Duration::hours(2));
        row["field1"] = json!("28.4");
        let recent = parse_feed(&row).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = calls.clone();
        let state = isolated_state(Router::new().route(
            "/channels/123/feeds.json",
            get(move || {
                counter.fetch_add(1, Ordering::SeqCst);
                async { (StatusCode::INTERNAL_SERVER_ERROR, "gagal") }
            }),
        ))
        .await;
        state
            .local
            .as_ref()
            .unwrap()
            .save(&[recent.clone()], Some(now))
            .await
            .unwrap();

        let result = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("24h".into()),
            }),
        )
        .await
        .unwrap()
        .0;
        assert!(!result.complete);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(result.covered_from, Some(recent.recorded_at));
        let temp = &result.metrics[0];
        assert_eq!(temp.max.as_ref().unwrap().value, 28.4);
        assert_eq!(temp.count, 1);

        // Hasil sebagian di-cache sebentar agar tampilan berulang tidak membanjiri ThingSpeak.
        let again = summary(
            State(state.clone()),
            Query(SummaryQuery {
                period: Some("24h".into()),
            }),
        )
        .await
        .unwrap()
        .0;
        assert!(!again.complete);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
