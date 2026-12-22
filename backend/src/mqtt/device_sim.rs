//! Simulator perangkat fisik (virtual ESP32) yang berbicara lewat broker MQTT.
//!
//! Modul ini meniru firmware pada [kontrak MQTT README](../../README.md): subscribe
//! `cmd/#`, publikasikan `telemetry` tiap 2 detik, `status` sebagai birth message
//! sekaligus LWT, dan `ack` untuk setiap perintah. Dengan begitu Hardware Mode bisa
//! diuji ujung-ke-ujung tanpa perangkat keras — broker tetap jadi satu-satunya
//! perantara, jadi jalur yang dijalankan backend identik dengan perangkat sungguhan.

use crate::config::MqttConfig;
use crate::database::DEFAULT_DEVICE_ID;
use aquasense_shared::MqttSimulatorStatus;
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, LastWill, MqttOptions, Packet, Publish, QoS};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{watch, RwLock};
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;

/// Interval publikasi telemetri — mengikuti kontrak firmware (2 detik).
const TELEMETRY_INTERVAL: Duration = Duration::from_secs(2);
/// Jeda eksekusi feeder sebelum siap menerima porsi berikutnya (dalam tick).
const FEEDING_TICKS: u32 = 5;
/// Rentang porsi pakan yang diizinkan firmware (gram), sinkron dengan settings backend.
const PORTION_MIN_G: f64 = 0.5;
const PORTION_MAX_G: f64 = 50.0;
/// Batas atas pengisian air (%) sebelum pompa isi ditolak firmware.
const FILL_MAX_LEVEL: f64 = 98.0;

#[derive(Debug, Clone)]
struct SimHwState {
    tick: u64,
    temperature: f64,
    ph: f64,
    water_level: f64,
    turbidity: f64,
    dissolved_oxygen: f64,
    leak_detected: bool,
    sensor_error: bool,
    drain_pump_active: bool,
    fill_pump_active: bool,
    feeding_ticks_left: u32,
    last_telemetry_at: Option<DateTime<Utc>>,
}

impl Default for SimHwState {
    fn default() -> Self {
        Self {
            tick: 0,
            temperature: 27.3,
            ph: 7.18,
            water_level: 86.5,
            turbidity: 11.2,
            dissolved_oxygen: 7.48,
            leak_detected: false,
            sensor_error: false,
            drain_pump_active: false,
            fill_pump_active: false,
            feeding_ticks_left: 0,
            last_telemetry_at: None,
        }
    }
}

/// Payload perintah dari topik `cmd/#`. Semua field opsional karena firmware nyata
/// boleh mengirim field tambahan; ketidakhadiran ditangani oleh [`apply_command`].
#[derive(Debug, Default, Deserialize)]
struct CommandPayload {
    #[serde(default, alias = "commandId")]
    command_id: Option<String>,
    #[serde(default)]
    portion_grams: Option<f64>,
    #[serde(default)]
    active: Option<bool>,
    #[serde(default)]
    stop: Option<bool>,
}

enum CommandOutcome {
    Accepted(String),
    Rejected(String),
}

/// Ambil segmen aksi (`feed`, `drain_pump`, …) dari topik perintah.
/// Mengembalikan `None` untuk topik di luar prefix perangkat kita.
fn action_of<'a>(prefix: &str, topic: &'a str) -> Option<&'a str> {
    let base = format!("{}/{}/cmd/", prefix, DEFAULT_DEVICE_ID);
    let action = topic.strip_prefix(base.as_str())?.trim_end_matches('/');
    (!action.is_empty()).then_some(action)
}

/// Terapkan perintah ke state firmware. Murni dan mudah diuji: interlock pompa,
/// batas porsi, dan batas level air di sini — bukan di backend.
fn apply_command(state: &mut SimHwState, action: &str, payload: &CommandPayload) -> CommandOutcome {
    use CommandOutcome::{Accepted, Rejected};

    match action {
        "feed" => {
            let grams = match payload.portion_grams {
                Some(v) if v.is_finite() && (PORTION_MIN_G..=PORTION_MAX_G).contains(&v) => v,
                Some(v) => {
                    return Rejected(format!(
                        "porsi {:.1} g di luar rentang firmware {:.1}-{:.1} g",
                        v, PORTION_MIN_G, PORTION_MAX_G
                    ))
                }
                None => return Rejected("payload feed tanpa portion_grams".to_string()),
            };
            if state.feeding_ticks_left > 0 {
                return Rejected("feeder masih berjalan, tunggu hingga selesai".to_string());
            }
            state.feeding_ticks_left = FEEDING_TICKS;
            state.turbidity = (state.turbidity + 0.9).min(24.0);
            Accepted(format!("pakan {:.1} g terdispenser", grams))
        }
        "drain_pump" => {
            let active = payload.active.unwrap_or(false);
            if active && state.fill_pump_active {
                return Rejected("interlock: pompa isi masih aktif".to_string());
            }
            state.drain_pump_active = active;
            Accepted(format!("pompa kuras {}", if active { "ON" } else { "OFF" }))
        }
        "fill_pump" => {
            let active = payload.active.unwrap_or(false);
            if active && state.drain_pump_active {
                return Rejected("interlock: pompa kuras masih aktif".to_string());
            }
            if active && state.leak_detected {
                return Rejected("sensor kebocoran aktif, pengisian diblokir".to_string());
            }
            if active && state.water_level >= FILL_MAX_LEVEL {
                return Rejected(format!(
                    "level air {:.1}% sudah mencapai batas atas {:.0}%",
                    state.water_level, FILL_MAX_LEVEL
                ));
            }
            state.fill_pump_active = active;
            Accepted(format!("pompa isi {}", if active { "ON" } else { "OFF" }))
        }
        "emergency_stop" => {
            if payload.stop == Some(false) {
                return Rejected("emergency stop dianulir oleh pengirim".to_string());
            }
            state.drain_pump_active = false;
            state.fill_pump_active = false;
            state.feeding_ticks_left = 0;
            Accepted("semua aktuator dimatikan".to_string())
        }
        other => Rejected(format!("aksi '{}' tidak dikenal firmware", other)),
    }
}

/// Majukan fisika akuarium satu tick (2 detik), meniru perilaku simulator internal.
fn step(state: &mut SimHwState) {
    state.tick = state.tick.wrapping_add(1);
    let t = state.tick as f64;
    if state.feeding_ticks_left > 0 {
        state.feeding_ticks_left -= 1;
    }

    let target_temp = 27.25 + (t * 0.08).sin() * 0.32 + (t * 0.023).cos() * 0.12;
    state.temperature += (target_temp - state.temperature) * 0.18;

    let target_ph = 7.16 + (t * 0.05).cos() * 0.09;
    state.ph += (target_ph - state.ph) * 0.15;

    let target_do = 7.45 + (t * 0.06).sin() * 0.18;
    state.dissolved_oxygen += (target_do - state.dissolved_oxygen) * 0.18;

    if state.drain_pump_active && !state.fill_pump_active {
        state.water_level = (state.water_level - 3.6).max(20.0);
    } else if state.fill_pump_active && !state.drain_pump_active {
        state.water_level = (state.water_level + 3.6).min(FILL_MAX_LEVEL);
        state.temperature = (state.temperature - 0.03).max(25.2);
        state.turbidity = (state.turbidity - 0.35).max(5.5);
    } else {
        let ripple = (t * 0.11).sin() * 0.03;
        state.water_level = (state.water_level - 0.002 + ripple).clamp(50.0, 96.0);
    }

    if state.feeding_ticks_left > 0 {
        state.turbidity = (state.turbidity + 0.45).min(24.0);
    } else {
        let base_turb = 10.8 + (t * 0.04).sin() * 0.8;
        state.turbidity += (base_turb - state.turbidity) * 0.08;
    }

    // Jaring pengaman terakhir: kedua pompa tidak pernah aktif bersamaan.
    if state.drain_pump_active && state.fill_pump_active {
        state.fill_pump_active = false;
    }
}

fn round(value: f64, digits: i32) -> f64 {
    let factor = 10f64.powi(digits);
    (value * factor).round() / factor
}

fn telemetry_value(state: &SimHwState) -> Value {
    json!({
        "device_id": DEFAULT_DEVICE_ID,
        "temperature": round(state.temperature, 2),
        "ph": round(state.ph, 2),
        "water_level": round(state.water_level, 1),
        "turbidity": round(state.turbidity, 1),
        "dissolved_oxygen": round(state.dissolved_oxygen, 2),
        "leak_detected": state.leak_detected,
        "sensor_error": state.sensor_error,
        "drain_pump_active": state.drain_pump_active,
        "fill_pump_active": state.fill_pump_active,
    })
}

fn build_options(config: &MqttConfig) -> (MqttOptions, String) {
    // Client ID wajib berbeda dari sesi utama (`-hub`) dan uji koneksi (`-probe`).
    let client_id = format!("{}-device", config.client_id);
    let mut opts = MqttOptions::new(
        client_id.clone(),
        config.broker_host.clone(),
        config.broker_port,
    );
    opts.set_keep_alive(Duration::from_secs(15));
    if let (Some(user), Some(pass)) = (&config.username, &config.password) {
        opts.set_credentials(user.clone(), pass.clone());
    }

    let status_topic = format!("{}/{}/status", config.topic_prefix, DEFAULT_DEVICE_ID);
    opts.set_last_will(LastWill::new(
        status_topic,
        r#"{"online":false}"#.to_string(),
        QoS::AtLeastOnce,
        true,
    ));
    (opts, client_id)
}

struct RunHandle {
    stop: watch::Sender<bool>,
    task: JoinHandle<()>,
}

/// Simulator perangkat: satu sesi MQTT yang bisa dimulai/dihentikan saat runtime.
#[derive(Clone)]
pub struct MqttDeviceSimulator {
    config: MqttConfig,
    state: Arc<RwLock<SimHwState>>,
    run: Arc<RwLock<Option<RunHandle>>>,
}

impl MqttDeviceSimulator {
    pub fn new(config: MqttConfig) -> Self {
        Self {
            config,
            state: Arc::new(RwLock::new(SimHwState::default())),
            run: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn is_running(&self) -> bool {
        self.run.read().await.is_some()
    }

    /// Mulai sesi simulator. Idempoten — panggilan berulang tidak membuat sesi ganda.
    pub async fn start(&self) -> anyhow::Result<()> {
        let mut guard = self.run.write().await;
        if guard.is_some() {
            return Ok(());
        }

        let (tx, rx) = watch::channel(false);
        let stop_probe = tx.clone();
        let this = self.clone();
        let task = tokio::spawn(async move {
            this.run_loop(rx).await;
            // Bersihkan hanya bila ini masih sesi yang sama (hindari lomba dengan start baru).
            let mut current = this.run.write().await;
            if current
                .as_ref()
                .map(|h| h.stop.same_channel(&stop_probe))
                .unwrap_or(false)
            {
                *current = None;
            }
        });
        *guard = Some(RunHandle { stop: tx, task });
        Ok(())
    }

    /// Hentikan sesi simulator dan tunggu task-nya benar-benar selesai.
    pub async fn stop(&self) {
        let handle = self.run.write().await.take();
        if let Some(handle) = handle {
            let _ = handle.stop.send(true);
            let _ = handle.task.await;
        }
    }

    pub async fn set_enabled(&self, enabled: bool) -> anyhow::Result<()> {
        if enabled {
            self.start().await
        } else {
            self.stop().await;
            Ok(())
        }
    }

    pub async fn status(&self) -> MqttSimulatorStatus {
        let running = self.is_running().await;
        let s = self.state.read().await;
        MqttSimulatorStatus {
            // Diisi oleh pemanggil dari preferensi tersimpan di database.
            enabled: running,
            running,
            broker_host: self.config.broker_host.clone(),
            broker_port: self.config.broker_port,
            client_id: format!("{}-device", self.config.client_id),
            topic_prefix: self.config.topic_prefix.clone(),
            water_level: round(s.water_level, 1),
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            last_telemetry_at: s.last_telemetry_at,
            message: if running {
                "Simulator perangkat aktif: telemetri dipublikasikan ke broker.".to_string()
            } else {
                "Simulator perangkat tidak berjalan.".to_string()
            },
        }
    }

    async fn run_loop(&self, mut stop: watch::Receiver<bool>) {
        // State fisik disegarkan tiap sesi agar tidak mewarisi kondisi sesi sebelumnya.
        *self.state.write().await = SimHwState::default();

        let (opts, client_id) = build_options(&self.config);
        let broker = format!("{}:{}", self.config.broker_host, self.config.broker_port);
        let (client, mut eventloop) = AsyncClient::new(opts, 16);

        let base = format!("{}/{}", self.config.topic_prefix, DEFAULT_DEVICE_ID);
        let cmd_filter = format!("{}/cmd/#", base);
        let status_topic = format!("{}/status", base);
        let telemetry_topic = format!("{}/telemetry", base);

        let mut interval = tokio::time::interval(TELEMETRY_INTERVAL);
        interval.set_missed_tick_behavior(MissedTickBehavior::Delay);

        let mut connected = false;
        let mut backoff_secs: u64 = 1;
        let mut warn_next = true;

        tracing::info!(client_id = %client_id, broker = %broker, "Simulator perangkat MQTT dimulai");

        loop {
            tokio::select! {
                _ = stop.changed() => break,
                event = eventloop.poll() => match event {
                    Ok(Event::Incoming(Packet::ConnAck(_))) => {
                        backoff_secs = 1;
                        warn_next = true;
                        if let Err(err) = client
                            .publish(&status_topic, QoS::AtLeastOnce, true, r#"{"online":true}"#)
                            .await
                        {
                            tracing::warn!(error = %err, "Gagal mempublikasikan status online simulator");
                        }
                        if let Err(err) = client.subscribe(&cmd_filter, QoS::AtLeastOnce).await {
                            tracing::warn!(error = %err, topic = %cmd_filter, "Gagal subscribe topik perintah simulator");
                        }
                        connected = true;
                        tracing::info!(broker = %broker, "Simulator perangkat terhubung ke broker MQTT");
                    }
                    Ok(Event::Incoming(Packet::Publish(p))) => self.on_command(&client, &p).await,
                    Ok(_) => {}
                    Err(err) => {
                        connected = false;
                        if warn_next {
                            tracing::warn!(error = %err, "Koneksi simulator terputus, mencoba ulang");
                            warn_next = false;
                        } else {
                            tracing::debug!(error = %err, "Koneksi simulator terputus, mencoba ulang");
                        }
                        tokio::select! {
                            _ = stop.changed() => break,
                            _ = tokio::time::sleep(Duration::from_secs(backoff_secs)) => {}
                        }
                        backoff_secs = (backoff_secs * 2).min(15);
                    }
                },
                _ = interval.tick(), if connected => {
                    self.publish_telemetry(&client, &telemetry_topic).await;
                }
            }
        }

        // Publikasikan offline secara eksplisit: disconnect yang rapi tidak memicu LWT.
        // Kedua request hanya ditulis bila eventloop tetap dipoll, jadi poll dilanjutkan
        // sampai DISCONNECT benar-benar keluar dari socket.
        let _ = client
            .publish(&status_topic, QoS::AtLeastOnce, true, r#"{"online":false}"#)
            .await;
        let _ = client.disconnect().await;

        let deadline = tokio::time::Instant::now() + Duration::from_secs(1);
        loop {
            match tokio::time::timeout_at(deadline, eventloop.poll()).await {
                Ok(Ok(Event::Outgoing(rumqttc::Outgoing::Disconnect))) => break,
                Ok(Ok(_)) => {}
                // Koneksi sudah mati atau waktu habis — tidak ada lagi yang bisa dikirim.
                Ok(Err(_)) | Err(_) => break,
            }
        }
        tracing::info!(client_id = %client_id, "Simulator perangkat MQTT dihentikan");
    }

    async fn publish_telemetry(&self, client: &AsyncClient, topic: &str) {
        let mut state = self.state.write().await;
        step(&mut state);
        state.last_telemetry_at = Some(Utc::now());
        let payload = telemetry_value(&state);
        drop(state);

        if let Err(err) = client
            .publish(topic, QoS::AtLeastOnce, false, payload.to_string())
            .await
        {
            tracing::warn!(error = %err, "Gagal mempublikasikan telemetri simulator");
        }
    }

    async fn on_command(&self, client: &AsyncClient, p: &Publish) {
        let topic = p.topic.as_str();
        let Some(action) = action_of(&self.config.topic_prefix, topic) else {
            tracing::debug!(topic, "Topik perintah di luar prefix simulator diabaikan");
            return;
        };
        let body = String::from_utf8_lossy(&p.payload);

        let payload: CommandPayload = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, action, "Payload perintah simulator bukan JSON valid");
                self.publish_ack(
                    client,
                    None,
                    action,
                    false,
                    format!("payload bukan JSON valid: {}", err),
                )
                .await;
                return;
            }
        };

        let mut state = self.state.write().await;
        let (accepted, message) = match apply_command(&mut state, action, &payload) {
            CommandOutcome::Accepted(msg) => (true, msg),
            CommandOutcome::Rejected(msg) => (false, msg),
        };
        drop(state);

        tracing::info!(
            command_id = payload.command_id.as_deref().unwrap_or("-"),
            action,
            accepted,
            message = %message,
            "Perintah diproses simulator perangkat"
        );
        self.publish_ack(
            client,
            payload.command_id.as_deref(),
            action,
            accepted,
            message,
        )
        .await;
    }

    async fn publish_ack(
        &self,
        client: &AsyncClient,
        command_id: Option<&str>,
        action: &str,
        accepted: bool,
        message: String,
    ) {
        let state = self.state.read().await;
        let payload = json!({
            "command_id": command_id.unwrap_or_default(),
            "action": action,
            "accepted": accepted,
            "message": message,
            "drain_pump_active": state.drain_pump_active,
            "fill_pump_active": state.fill_pump_active,
        });
        drop(state);

        let topic = format!("{}/{}/ack", self.config.topic_prefix, DEFAULT_DEVICE_ID);
        if let Err(err) = client
            .publish(topic, QoS::AtLeastOnce, false, payload.to_string())
            .await
        {
            tracing::warn!(error = %err, "Gagal mempublikasikan ack simulator");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payload(raw: &str) -> CommandPayload {
        serde_json::from_str(raw).expect("payload valid")
    }

    #[test]
    fn action_of_hanya_mengambil_topik_perangkat_kita() {
        let prefix = "aquasense/devices";
        assert_eq!(
            action_of(prefix, "aquasense/devices/AQ-IOT-001/cmd/feed"),
            Some("feed")
        );
        assert_eq!(
            action_of(prefix, "aquasense/devices/AQ-IOT-001/cmd/emergency_stop"),
            Some("emergency_stop")
        );
        assert_eq!(
            action_of(prefix, "aquasense/other/AQ-IOT-001/cmd/feed"),
            None
        );
        assert_eq!(action_of(prefix, "random/topic"), None);
        assert_eq!(action_of(prefix, "aquasense/devices/AQ-IOT-001/cmd/"), None);
    }

    #[test]
    fn interlock_mencegah_dua_pompa_aktif_bersamaan() {
        let mut state = SimHwState::default();

        assert!(matches!(
            apply_command(&mut state, "drain_pump", &payload(r#"{"active":true}"#)),
            CommandOutcome::Accepted(_)
        ));
        assert!(state.drain_pump_active);

        // Pompa isi harus ditolak selama pompa kuras menyala.
        let outcome = apply_command(&mut state, "fill_pump", &payload(r#"{"active":true}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
        assert!(!state.fill_pump_active);

        // Kebalikannya juga berlaku.
        state.drain_pump_active = false;
        assert!(matches!(
            apply_command(&mut state, "fill_pump", &payload(r#"{"active":true}"#)),
            CommandOutcome::Accepted(_)
        ));
        let outcome = apply_command(&mut state, "drain_pump", &payload(r#"{"active":true}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
        assert!(!state.drain_pump_active);
    }

    #[test]
    fn feed_menolak_porsi_di_luar_rentang_dan_saat_feeder_sibuk() {
        let mut state = SimHwState::default();

        let outcome = apply_command(&mut state, "feed", &payload(r#"{"portion_grams":99.0}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
        assert_eq!(state.feeding_ticks_left, 0);

        let outcome = apply_command(&mut state, "feed", &payload(r#"{"portion_grams":3.5}"#));
        assert!(matches!(outcome, CommandOutcome::Accepted(_)));
        assert!(state.feeding_ticks_left > 0);

        // Feeder masih berjalan — porsi kedua ditolak.
        let outcome = apply_command(&mut state, "feed", &payload(r#"{"portion_grams":2.0}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));

        // Tanpa portion_grams juga ditolak, bukan ditebak.
        let outcome = apply_command(&mut state, "feed", &payload(r#"{}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
    }

    #[test]
    fn fill_pump_diblokir_saata_air_penuh_atau_bocor() {
        let mut state = SimHwState::default();

        state.water_level = 98.0;
        let outcome = apply_command(&mut state, "fill_pump", &payload(r#"{"active":true}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));

        state.water_level = 80.0;
        state.leak_detected = true;
        let outcome = apply_command(&mut state, "fill_pump", &payload(r#"{"active":true}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
        assert!(!state.fill_pump_active);
    }

    #[test]
    fn emergency_stop_mematikan_semua_aktuator() {
        let mut state = SimHwState::default();
        state.drain_pump_active = true;
        state.feeding_ticks_left = 3;

        let outcome = apply_command(&mut state, "emergency_stop", &payload(r#"{"stop":true}"#));
        assert!(matches!(outcome, CommandOutcome::Accepted(_)));
        assert!(!state.drain_pump_active);
        assert!(!state.fill_pump_active);
        assert_eq!(state.feeding_ticks_left, 0);
    }

    #[test]
    fn aksi_tidak_dikenal_ditolak_bukan_dijalankan() {
        let mut state = SimHwState::default();
        let outcome = apply_command(&mut state, "reboot", &payload(r#"{}"#));
        assert!(matches!(outcome, CommandOutcome::Rejected(_)));
        assert!(!state.drain_pump_active);
        assert!(!state.fill_pump_active);
    }

    #[test]
    fn step_menjaga_rentang_sensor_dan_interlock_pompa() {
        let mut state = SimHwState::default();
        for _ in 0..500 {
            step(&mut state);
            assert!(state.water_level.is_finite());
            assert!((0.0..=100.0).contains(&state.water_level));
            assert!((0.0..=14.0).contains(&state.ph));
            assert!(!(state.drain_pump_active && state.fill_pump_active));
        }

        state.drain_pump_active = true;
        for _ in 0..200 {
            step(&mut state);
        }
        assert!(state.water_level <= 96.0);
        assert!(!(state.drain_pump_active && state.fill_pump_active));
    }

    #[test]
    fn telemetry_mengikuti_format_kontrak_firmware() {
        let state = SimHwState::default();
        let value = telemetry_value(&state);
        assert_eq!(value["device_id"], DEFAULT_DEVICE_ID);
        assert!(value["temperature"].as_f64().is_some());
        assert!(value["ph"].as_f64().is_some());
        assert!(value["water_level"].as_f64().is_some());
        assert!(value["drain_pump_active"].is_boolean());
        assert!(value["fill_pump_active"].is_boolean());
    }

    // ── Uji end-to-end dengan broker MQTT mini di dalam proses ──────────────
    //
    // Broker tiruan ini hanya mengimplementasikan paket yang dipakai simulator
    // (CONNECT/CONNACK, SUBSCRIBE/SUBACK, PUBLISH/PUBACK, PINGREQ/PINGRESP,
    // DISCONNECT). Satu task menulis dan satu task membaca agar pembacaan paket
    // tidak pernah batal di tengah jalan — pembatalan itu akan merusak offset TCP.

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::sync::mpsc;

    type Frame = (u8, Vec<u8>);
    type Observation = (String, Vec<u8>);

    async fn read_packet(stream: &mut tokio::net::tcp::OwnedReadHalf) -> std::io::Result<Frame> {
        let mut header = [0u8; 1];
        stream.read_exact(&mut header).await?;
        let mut remaining = 0usize;
        let mut multiplier = 1usize;
        for _ in 0..4 {
            let mut byte = [0u8; 1];
            stream.read_exact(&mut byte).await?;
            remaining += (byte[0] & 0x7F) as usize * multiplier;
            if byte[0] & 0x80 == 0 {
                break;
            }
            multiplier *= 128;
        }
        let mut payload = vec![0u8; remaining];
        if remaining > 0 {
            stream.read_exact(&mut payload).await?;
        }
        Ok((header[0], payload))
    }

    async fn write_packet(
        stream: &mut tokio::net::tcp::OwnedWriteHalf,
        byte1: u8,
        payload: &[u8],
    ) -> std::io::Result<()> {
        let mut frame = vec![byte1];
        let mut remaining = payload.len();
        loop {
            let mut digit = (remaining % 128) as u8;
            remaining /= 128;
            if remaining > 0 {
                digit |= 0x80;
            }
            frame.push(digit);
            if remaining == 0 {
                break;
            }
        }
        frame.extend_from_slice(payload);
        stream.write_all(&frame).await
    }

    /// Susun frame PUBLISH (QoS 1) dari topik + body — dipakai test untuk
    /// menyuntikkan perintah seolah-olah datang dari firmware.
    fn publish_frame(topic: &str, body: &str) -> Frame {
        let mut payload = Vec::new();
        payload.extend_from_slice(&(topic.len() as u16).to_be_bytes());
        payload.extend_from_slice(topic.as_bytes());
        payload.extend_from_slice(&[0x00, 0x07]);
        payload.extend_from_slice(body.as_bytes());
        (0x32, payload)
    }

    struct MiniBroker {
        port: u16,
        frames: mpsc::UnboundedSender<Frame>,
        observed: mpsc::UnboundedReceiver<Observation>,
    }

    async fn start_broker() -> MiniBroker {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind broker");
        let port = listener.local_addr().expect("alamat broker").port();
        let (frame_tx, frame_rx) = mpsc::unbounded_channel::<Frame>();
        let (obs_tx, obs_rx) = mpsc::unbounded_channel::<Observation>();
        let frames_for_test = frame_tx.clone();

        tokio::spawn(async move {
            let Ok((stream, _)) = listener.accept().await else {
                return;
            };
            let (rd, wr) = stream.into_split();

            // Satu-satunya penulis ke socket: menerima balasan dari pembaca
            // maupun perintah dari test melalui channel yang sama.
            tokio::spawn(async move {
                let mut wr = wr;
                let mut rx = frame_rx;
                while let Some((byte1, payload)) = rx.recv().await {
                    if write_packet(&mut wr, byte1, &payload).await.is_err() {
                        break;
                    }
                }
            });

            let mut rd = rd;
            while let Ok((header, payload)) = read_packet(&mut rd).await {
                match header >> 4 {
                    // CONNECT → CONNACK
                    1 => {
                        let _ = frame_tx.send((0x20, vec![0x00, 0x00]));
                    }
                    // SUBSCRIBE → SUBACK + catat filter yang diminta
                    8 => {
                        let pid = [payload[0], payload[1]];
                        let mut codes = vec![0x01];
                        let mut idx = 2;
                        let mut filters = Vec::new();
                        while idx + 2 <= payload.len() {
                            let len = u16::from_be_bytes([payload[idx], payload[idx + 1]]) as usize;
                            idx += 2;
                            if idx + len > payload.len() {
                                break;
                            }
                            filters.push(String::from_utf8_lossy(&payload[idx..idx + len]).into());
                            idx += len + 1;
                            codes.push(0x01);
                        }
                        codes.remove(0);
                        let mut suback = vec![pid[0], pid[1]];
                        suback.extend_from_slice(&codes);
                        let _ = frame_tx.send((0x90, suback));
                        for filter in filters {
                            let _ = obs_tx.send((filter, Vec::new()));
                        }
                    }
                    // PUBLISH dari simulator → PUBACK bila QoS > 0, lalu catat
                    3 => {
                        let qos = (header >> 1) & 0x03;
                        let mut idx = 0;
                        let topic_len =
                            u16::from_be_bytes([payload[idx], payload[idx + 1]]) as usize;
                        idx += 2;
                        let topic =
                            String::from_utf8_lossy(&payload[idx..idx + topic_len]).to_string();
                        idx += topic_len;
                        if qos > 0 {
                            let pid = [payload[idx], payload[idx + 1]];
                            idx += 2;
                            let _ = frame_tx.send((0x40, pid.to_vec()));
                        }
                        let _ = obs_tx.send((topic, payload[idx..].to_vec()));
                    }
                    // PINGREQ → PINGRESP
                    12 => {
                        let _ = frame_tx.send((0xD0, Vec::new()));
                    }
                    // DISCONNECT → selesai
                    14 => break,
                    _ => {}
                }
            }
        });

        MiniBroker {
            port,
            frames: frames_for_test,
            observed: obs_rx,
        }
    }

    /// Ambil observasi berikutnya yang cocok; pesan lain dibuang (urutan FIFO).
    async fn wait_for(
        observed: &mut mpsc::UnboundedReceiver<Observation>,
        label: &str,
        mut predicate: impl FnMut(&str, &str) -> bool,
    ) -> (String, String) {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(8);
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            let message = tokio::time::timeout(remaining, observed.recv())
                .await
                .unwrap_or_else(|_| panic!("timeout menunggu observasi: {label}"))
                .unwrap_or_else(|| panic!("broker berhenti saat menunggu: {label}"));
            let topic = message.0;
            let body = String::from_utf8_lossy(&message.1).to_string();
            if predicate(&topic, &body) {
                return (topic, body);
            }
        }
    }

    #[tokio::test]
    async fn simulator_end_to_end_lewat_broker_mini() {
        let broker = start_broker().await;
        let config = MqttConfig {
            broker_host: "127.0.0.1".to_string(),
            broker_port: broker.port,
            client_id: "aquasense-hub-01".to_string(),
            username: None,
            password: None,
            topic_prefix: "aquasense/devices".to_string(),
            ack_timeout_ms: 3000,
            device_sim_enabled: true,
        };

        let sim = MqttDeviceSimulator::new(config);
        sim.start().await.expect("simulator harus bisa dimulai");
        // Start kedua tidak boleh membuat sesi ganda.
        sim.start().await.expect("start idempoten");
        assert!(sim.is_running().await);

        let base = "aquasense/devices/AQ-IOT-001";
        let mut observed = broker.observed;

        // 1. Birth message retained sebelum yang lain.
        let (_, body) = wait_for(&mut observed, "status online", |topic, body| {
            topic == format!("{}/status", base) && body.contains("\"online\":true")
        })
        .await;
        assert!(body.contains("\"online\":true"));

        // 2. Simulator subscribe topik perintah.
        wait_for(&mut observed, "subscribe cmd", |topic, _| {
            topic == format!("{}/cmd/#", base)
        })
        .await;

        // 3. Telemetri mengalir dengan format kontrak firmware.
        let (_, body) = wait_for(&mut observed, "telemetri", |topic, body| {
            topic == format!("{}/telemetry", base) && body.contains("temperature")
        })
        .await;
        let telemetry: Value = serde_json::from_str(&body).expect("telemetri JSON valid");
        assert_eq!(telemetry["device_id"], DEFAULT_DEVICE_ID);
        assert!(telemetry["drain_pump_active"].is_boolean());

        // 4. Perintah pompa kuras diterima dan di-ack.
        broker
            .frames
            .send(publish_frame(
                &format!("{}/cmd/drain_pump", base),
                r#"{"command_id":"cmd-drain-1","active":true}"#,
            ))
            .expect("kirim perintah drain");
        let (_, body) = wait_for(&mut observed, "ack drain", |topic, body| {
            topic == format!("{}/ack", base) && body.contains("cmd-drain-1")
        })
        .await;
        let ack: Value = serde_json::from_str(&body).expect("ack JSON valid");
        assert_eq!(ack["accepted"], true);
        assert_eq!(ack["drain_pump_active"], true);

        // 5. Interlock: pompa isi harus ditolak selama pompa kuras menyala.
        broker
            .frames
            .send(publish_frame(
                &format!("{}/cmd/fill_pump", base),
                r#"{"command_id":"cmd-fill-1","active":true}"#,
            ))
            .expect("kirim perintah fill");
        let (_, body) = wait_for(&mut observed, "ack fill ditolak", |topic, body| {
            topic == format!("{}/ack", base) && body.contains("cmd-fill-1")
        })
        .await;
        let ack: Value = serde_json::from_str(&body).expect("ack JSON valid");
        assert_eq!(ack["accepted"], false);
        assert_eq!(ack["fill_pump_active"], false);
        assert!(ack["message"].as_str().unwrap().contains("interlock"));

        // 6. Porsi di luar rentang firmware ditolak.
        broker
            .frames
            .send(publish_frame(
                &format!("{}/cmd/feed", base),
                r#"{"command_id":"cmd-feed-1","portion_grams":999}"#,
            ))
            .expect("kirim perintah feed");
        let (_, body) = wait_for(&mut observed, "ack feed ditolak", |topic, body| {
            topic == format!("{}/ack", base) && body.contains("cmd-feed-1")
        })
        .await;
        let ack: Value = serde_json::from_str(&body).expect("ack JSON valid");
        assert_eq!(ack["accepted"], false);

        // 7. Berhenti → status offline dikirim sebelum disconnect rapi.
        sim.stop().await;
        assert!(!sim.is_running().await);
        wait_for(&mut observed, "status offline", |topic, body| {
            topic == format!("{}/status", base) && body.contains("\"online\":false")
        })
        .await;

        // Berhenti dua kali aman.
        sim.stop().await;
    }
}
