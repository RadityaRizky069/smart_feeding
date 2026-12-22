use crate::automation::safety::MAX_SENSOR_FRESHNESS_SECS;
use crate::config::MqttConfig;
use crate::database::DEFAULT_DEVICE_ID;
use crate::device::{ActuatorAck, DeviceAdapter, DeviceHealth, DeviceTelemetry};
use crate::services::notification::NotificationService;
use crate::websocket::WsHub;
use aquasense_shared::{DeviceMode, MqttTestResponse, WsEvent};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, Publish, QoS};
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{oneshot, Notify, RwLock};
use tokio::time::MissedTickBehavior;
use uuid::Uuid;

/// Hasil konfirmasi (ack) dari perangkat fisik.
pub mod device_sim;

#[derive(Debug, Clone)]
pub enum AckOutcome {
    Accepted(String),
    Rejected(String),
}

#[derive(Debug, Clone)]
struct HardwareState {
    /// Status tautan hub ke broker (bukan status perangkat).
    broker_connected: bool,
    /// Koneksi broker pernah diuji & berhasil (gerbang Hardware Mode).
    verified: bool,
    latest_telemetry: Option<DeviceTelemetry>,
    last_telemetry_at: Option<DateTime<Utc>>,
    /// Ada telemetri baru yang belum dikonsumsi loop scheduler.
    telemetry_dirty: bool,
    /// Status perangkat dari topik `status` (LWT). `None` = belum pernah dilaporkan.
    status_online: Option<bool>,
    drain_pump_active: bool,
    fill_pump_active: bool,
    last_seen: DateTime<Utc>,
}

impl Default for HardwareState {
    fn default() -> Self {
        Self {
            broker_connected: false,
            verified: false,
            latest_telemetry: None,
            last_telemetry_at: None,
            telemetry_dirty: false,
            status_online: None,
            drain_pump_active: false,
            fill_pump_active: false,
            last_seen: Utc::now(),
        }
    }
}

impl HardwareState {
    fn status_label(&self) -> String {
        match (self.broker_connected, self.verified) {
            (true, true) => "connected_verified",
            (true, false) => "connected_unverified",
            (false, _) => "disconnected",
        }
        .to_string()
    }

    fn telemetry_is_fresh(&self, now: DateTime<Utc>) -> bool {
        self.last_telemetry_at
            .map(|t| (now - t).num_seconds() <= MAX_SENSOR_FRESHNESS_SECS)
            .unwrap_or(false)
    }

    /// Perangkat dianggap hidup bila tautan broker aktif, broker terverifikasi,
    /// telemetri segar, dan perangkat tidak dilaporkan offline oleh LWT.
    fn is_device_online(&self, now: DateTime<Utc>) -> bool {
        self.broker_connected
            && self.verified
            && self.telemetry_is_fresh(now)
            && self.status_online != Some(false)
    }
}

/// Adapter perangkat fisik: hanya memegang konfigurasi, klien MQTT, dan state.
/// Pembacaan/percakapan dengan DB & WebSocket ditangani oleh [`MqttBridge`].
#[derive(Clone)]
pub struct MqttDeviceAdapter {
    config: MqttConfig,
    state: Arc<RwLock<HardwareState>>,
    client: Arc<RwLock<Option<AsyncClient>>>,
    pending: Arc<RwLock<HashMap<String, oneshot::Sender<AckOutcome>>>>,
    reconnect: Arc<Notify>,
}

impl MqttDeviceAdapter {
    pub fn new(config: MqttConfig) -> Self {
        Self {
            config,
            state: Arc::new(RwLock::new(HardwareState::default())),
            client: Arc::new(RwLock::new(None)),
            pending: Arc::new(RwLock::new(HashMap::new())),
            reconnect: Arc::new(Notify::new()),
        }
    }

    pub fn config(&self) -> &MqttConfig {
        &self.config
    }

    pub async fn status_info(&self) -> (bool, String) {
        let s = self.state.read().await;
        (s.verified, s.status_label())
    }

    pub async fn set_verified(&self, verified: bool) {
        self.state.write().await.verified = verified;
    }

    /// Definisi "perangkat hidup" yang dipakai untuk status koneksi di UI
    /// maupun untuk gerbang keselamatan otomasi.
    pub async fn device_is_online(&self) -> bool {
        let s = self.state.read().await;
        s.is_device_online(Utc::now())
    }

    /// Bangunkan loop koneksi agar segera mencoba ulang (dipakai setelah uji koneksi).
    pub fn request_reconnect(&self) {
        self.reconnect.notify_one();
    }

    async fn set_broker_connected(&self, value: bool) -> bool {
        let mut s = self.state.write().await;
        if s.broker_connected == value {
            return false;
        }
        s.broker_connected = value;
        true
    }

    async fn ensure_ready(&self) -> anyhow::Result<()> {
        let s = self.state.read().await;
        if !s.verified {
            anyhow::bail!(
                "Broker MQTT belum diverifikasi. Buka halaman Perangkat lalu tekan \"Uji Koneksi MQTT\"."
            );
        }
        if !s.broker_connected {
            anyhow::bail!(
                "Tautan ke broker MQTT ({}:{}) tidak aktif. Pastikan broker berjalan lalu uji koneksi ulang.",
                self.config.broker_host,
                self.config.broker_port
            );
        }
        Ok(())
    }

    async fn begin_command(
        &self,
        action: &str,
        payload: &Value,
        command_id: &str,
    ) -> anyhow::Result<Option<oneshot::Receiver<AckOutcome>>> {
        self.ensure_ready().await?;
        let client = self
            .client
            .read()
            .await
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Klien MQTT belum terhubung ke perangkat fisik."))?;

        let rx = if self.config.ack_timeout_ms > 0 {
            let (tx, rx) = oneshot::channel();
            self.pending
                .write()
                .await
                .insert(command_id.to_string(), tx);
            Some(rx)
        } else {
            None
        };

        let topic = format!(
            "{}/{}/cmd/{}",
            self.config.topic_prefix, DEFAULT_DEVICE_ID, action
        );
        if let Err(err) = client
            .publish(topic, QoS::AtLeastOnce, false, payload.to_string())
            .await
        {
            self.pending.write().await.remove(command_id);
            return Err(anyhow::anyhow!("Gagal mengirim perintah MQTT: {}", err));
        }
        Ok(rx)
    }

    async fn finish_command(
        &self,
        command_id: &str,
        rx: Option<oneshot::Receiver<AckOutcome>>,
    ) -> anyhow::Result<String> {
        let Some(rx) = rx else {
            return Ok(
                "Perintah dikirim ke broker MQTT (konfirmasi perangkat dinonaktifkan).".to_string(),
            );
        };
        let timeout_ms = self.config.ack_timeout_ms;
        match tokio::time::timeout(Duration::from_millis(timeout_ms), rx).await {
            Ok(Ok(AckOutcome::Accepted(msg))) => Ok(if msg.is_empty() {
                "Perangkat mengonfirmasi perintah.".to_string()
            } else {
                msg
            }),
            Ok(Ok(AckOutcome::Rejected(msg))) => Err(anyhow::anyhow!(
                "Perangkat menolak perintah: {}",
                if msg.is_empty() {
                    "tanpa keterangan"
                } else {
                    &msg
                }
            )),
            Ok(Err(_)) => {
                self.pending.write().await.remove(command_id);
                Err(anyhow::anyhow!(
                    "Sesi MQTT berhenti sebelum perangkat mengonfirmasi perintah."
                ))
            }
            Err(_) => {
                self.pending.write().await.remove(command_id);
                Err(anyhow::anyhow!(
                    "Perangkat tidak mengonfirmasi perintah dalam {} ms. Pastikan firmware mempublikasikan ack ke topik {}/{}/ack, atau set MQTT_ACK_TIMEOUT_MS=0 untuk mode tanpa konfirmasi.",
                    timeout_ms,
                    self.config.topic_prefix,
                    DEFAULT_DEVICE_ID
                ))
            }
        }
    }

    /// Uji koneksi broker (ConnAck) terpisah sekaligus menandai broker terverifikasi.
    pub async fn test_connection(&self) -> MqttTestResponse {
        // Client ID unik per probe agar dua pengujian paralel tidak saling
        // memutus sesi di broker MQTT.
        let opts = build_options(&self.config, &format!("probe-{}", Uuid::new_v4()));
        let (client, mut eventloop) = AsyncClient::new(opts, 8);

        let probe = async {
            loop {
                match eventloop.poll().await {
                    Ok(Event::Incoming(Packet::ConnAck(_))) => break Ok(()),
                    Ok(_) => {}
                    Err(err) => break Err(err.to_string()),
                }
            }
        };

        let result = match tokio::time::timeout(Duration::from_secs(3), probe).await {
            Ok(Ok(())) => Ok(()),
            Ok(Err(err)) => Err(err),
            Err(_) => Err("Timeout3 detik saat menunggu ConnAck dari broker.".to_string()),
        };
        let _ = client.disconnect().await;

        let host = self.config.broker_host.clone();
        let port = self.config.broker_port;

        match result {
            Ok(()) => {
                self.set_verified(true).await;
                self.request_reconnect();
                MqttTestResponse {
                    connected: true,
                    verified: true,
                    message: format!(
                        "Berhasil terhubung dan diverifikasi ke broker MQTT {}:{}.",
                        host, port
                    ),
                }
            }
            Err(err) => {
                self.set_verified(false).await;
                MqttTestResponse {
                    connected: false,
                    verified: false,
                    message: format!("Gagal terhubung ke broker MQTT {}:{} — {}", host, port, err),
                }
            }
        }
    }
}

#[async_trait]
impl DeviceAdapter for MqttDeviceAdapter {
    fn mode(&self) -> DeviceMode {
        DeviceMode::Hardware
    }

    async fn read_telemetry(&self) -> anyhow::Result<DeviceTelemetry> {
        let mut s = self.state.write().await;
        let last = s.last_telemetry_at.ok_or_else(|| {
            anyhow::anyhow!("Belum ada telemetri MQTT yang diterima dari perangkat.")
        })?;
        let age = (Utc::now() - last).num_seconds();
        if age > MAX_SENSOR_FRESHNESS_SECS {
            s.telemetry_dirty = false;
            anyhow::bail!("Telemetri MQTT usang ({} detik).", age);
        }
        if !s.telemetry_dirty {
            anyhow::bail!("Belum ada telemetri MQTT baru.");
        }
        s.telemetry_dirty = false;
        s.latest_telemetry
            .clone()
            .ok_or_else(|| anyhow::anyhow!("Telemetri MQTT tidak tersedia."))
    }

    async fn execute_feeding(
        &self,
        command_id: &str,
        portion_grams: f64,
    ) -> anyhow::Result<ActuatorAck> {
        let payload = json!({
            "command_id": command_id,
            "portion_grams": portion_grams,
            "timestamp": Utc::now().to_rfc3339(),
        });
        let rx = self.begin_command("feed", &payload, command_id).await?;
        let message = self.finish_command(command_id, rx).await?;
        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!("Perintah pakan {:.1} g — {}", portion_grams, message),
        })
    }

    async fn set_drain_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        {
            let s = self.state.read().await;
            if active && s.fill_pump_active {
                anyhow::bail!("Safety interlock: pompa isi masih aktif.");
            }
        }
        let payload = json!({
            "command_id": command_id,
            "active": active,
            "timestamp": Utc::now().to_rfc3339(),
        });
        let rx = self
            .begin_command("drain_pump", &payload, command_id)
            .await?;
        let result = self.finish_command(command_id, rx).await;
        self.apply_pump_result(true, active, &result).await;
        result.map(|message| ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!(
                "Pompa kuras {} — {}",
                if active { "ON" } else { "OFF" },
                message
            ),
        })
    }

    async fn set_fill_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        {
            let s = self.state.read().await;
            if active && s.drain_pump_active {
                anyhow::bail!("Safety interlock: pompa kuras masih aktif.");
            }
        }
        let payload = json!({
            "command_id": command_id,
            "active": active,
            "timestamp": Utc::now().to_rfc3339(),
        });
        let rx = self
            .begin_command("fill_pump", &payload, command_id)
            .await?;
        let result = self.finish_command(command_id, rx).await;
        self.apply_pump_result(false, active, &result).await;
        result.map(|message| ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!(
                "Pompa isi {} — {}",
                if active { "ON" } else { "OFF" },
                message
            ),
        })
    }

    async fn emergency_stop(&self) -> anyhow::Result<()> {
        let payload = json!({ "stop": true, "timestamp": Utc::now().to_rfc3339() });
        let client = self.client.read().await.clone();
        let Some(client) = client else {
            tracing::warn!(
                "Emergency stop tidak terkirim: klien MQTT tidak aktif. Status pompa dipertahankan (fail-safe)."
            );
            anyhow::bail!(
                "Klien MQTT tidak aktif; emergency stop tidak terkirim dan status pompa tidak diturunkan."
            );
        };
        let topic = format!(
            "{}/{}/cmd/emergency_stop",
            self.config.topic_prefix, DEFAULT_DEVICE_ID
        );
        if let Err(err) = client
            .publish(topic, QoS::AtLeastOnce, false, payload.to_string())
            .await
        {
            tracing::warn!(
                error = %err,
                "Gagal mengirim emergency_stop via MQTT; status pompa tidak diturunkan (fail-safe)"
            );
            return Err(anyhow::anyhow!(
                "Gagal mengirim emergency_stop via MQTT: {}. Status pompa dipertahankan demi keselamatan.",
                err
            ));
        }
        // Hanya turunkan keyakinan status pompa setelah publish berhasil.
        let mut s = self.state.write().await;
        s.drain_pump_active = false;
        s.fill_pump_active = false;
        Ok(())
    }

    async fn health(&self) -> DeviceHealth {
        let s = self.state.read().await;
        let now = Utc::now();
        let online = s.is_device_online(now);
        DeviceHealth {
            online,
            mode: DeviceMode::Hardware,
            mqtt_status: s.status_label(),
            drain_pump_ready: online,
            fill_pump_ready: online,
            feeder_ready: online,
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            last_seen: s.last_telemetry_at.unwrap_or(s.last_seen),
        }
    }
}

impl MqttDeviceAdapter {
    /// Setelah perintah dipublikasikan, status aktuator dianggap mengikuti perintah.
    /// Bila tidak ada konfirmasi, kita berasumsi aktuator **menyala** (konservatif)
    /// agar interlock pompa tidak pernah meloloskan dua pompa sekaligus.
    async fn apply_pump_result(
        &self,
        is_drain: bool,
        active: bool,
        result: &anyhow::Result<String>,
    ) {
        let belief = if result.is_ok() { active } else { true };
        let mut s = self.state.write().await;
        if is_drain {
            s.drain_pump_active = belief;
        } else {
            s.fill_pump_active = belief;
        }
    }
}

fn build_options(config: &MqttConfig, suffix: &str) -> MqttOptions {
    let client_id = if suffix.is_empty() {
        config.client_id.clone()
    } else {
        format!("{}-{}", config.client_id, suffix)
    };
    let mut opts = MqttOptions::new(client_id, config.broker_host.clone(), config.broker_port);
    opts.set_keep_alive(Duration::from_secs(15));
    if let (Some(user), Some(pass)) = (&config.username, &config.password) {
        opts.set_credentials(user.clone(), pass.clone());
    }
    opts
}

/// Ambil segmen channel (`telemetry` / `status` / `ack`) dari topik masukan.
fn channel_of<'a>(prefix: &str, device_id: &str, topic: &'a str) -> Option<&'a str> {
    let base = format!("{}/{}/", prefix, device_id);
    let rest = topic.strip_prefix(base.as_str())?;
    rest.split('/').next().filter(|c| !c.is_empty())
}

fn parse_status(body: &str) -> Option<bool> {
    let trimmed = body.trim();
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        if let Some(flag) = value.get("online").and_then(|v| v.as_bool()) {
            return Some(flag);
        }
        if let Some(flag) = value.get("connected").and_then(|v| v.as_bool()) {
            return Some(flag);
        }
        if let Some(text) = value.get("status").and_then(|v| v.as_str()) {
            return normalize_status(text);
        }
        return None;
    }
    normalize_status(trimmed)
}

fn normalize_status(text: &str) -> Option<bool> {
    match text.trim().to_ascii_lowercase().as_str() {
        "online" | "up" | "connected" | "true" | "1" | "ok" => Some(true),
        "offline" | "down" | "disconnected" | "false" | "0" | "dead" => Some(false),
        _ => None,
    }
}

#[derive(Debug, Deserialize)]
struct TelemetryPayload {
    #[serde(alias = "deviceId")]
    device_id: Option<String>,
    temperature: f64,
    ph: f64,
    water_level: f64,
    #[serde(default)]
    turbidity: Option<f64>,
    #[serde(default)]
    dissolved_oxygen: Option<f64>,
    #[serde(default)]
    leak_detected: bool,
    #[serde(default)]
    sensor_error: bool,
    /// Hanya dipercaya bila dilaporkan; `None` = perangkat tidak mengirimkannya
    /// sehingga keyakinan backend atas status pompa tidak ditimpa oleh `false`.
    #[serde(default)]
    drain_pump_active: Option<bool>,
    #[serde(default)]
    fill_pump_active: Option<bool>,
}

fn validate_telemetry(t: &TelemetryPayload) -> Result<(), String> {
    if !t.temperature.is_finite() || !(-20.0..=80.0).contains(&t.temperature) {
        return Err(format!("suhu di luar rentang wajar: {}", t.temperature));
    }
    if !t.ph.is_finite() || !(0.0..=14.0).contains(&t.ph) {
        return Err(format!("pH di luar rentang 0-14: {}", t.ph));
    }
    if !t.water_level.is_finite() || !(0.0..=100.0).contains(&t.water_level) {
        return Err(format!(
            "ketinggian air di luar rentang 0-100: {}",
            t.water_level
        ));
    }
    if let Some(v) = t.turbidity {
        if !v.is_finite() || !(0.0..=4000.0).contains(&v) {
            return Err(format!("turbidity tidak wajar: {}", v));
        }
    }
    if let Some(v) = t.dissolved_oxygen {
        if !v.is_finite() || !(0.0..=30.0).contains(&v) {
            return Err(format!("dissolved oxygen tidak wajar: {}", v));
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
struct AckPayload {
    #[serde(default, alias = "commandId")]
    command_id: Option<String>,
    #[serde(default)]
    accepted: Option<bool>,
    #[serde(default, alias = "ok")]
    ok: Option<bool>,
    #[serde(default, alias = "success")]
    success: Option<bool>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default, alias = "reason")]
    reason: Option<String>,
    #[serde(default)]
    action: Option<String>,
    #[serde(default)]
    drain_pump_active: Option<bool>,
    #[serde(default)]
    fill_pump_active: Option<bool>,
}

impl AckPayload {
    fn accepted(&self) -> bool {
        let flag = self.accepted.or(self.ok).or(self.success);
        match flag {
            Some(v) => v,
            None => match self.reason.as_deref() {
                Some(_) => false,
                None => true,
            },
        }
    }

    fn message(&self) -> String {
        self.message
            .clone()
            .or_else(|| self.reason.clone())
            .unwrap_or_default()
    }
}

/// Jembatan MQTT: menjaga satu sesi persisten ke broker, subscribe topik
/// perangkat, lalu meneruskan telemetry/status/ack ke state adapter,
/// DB, dan WebSocket.
#[derive(Clone)]
pub struct MqttBridge {
    adapter: MqttDeviceAdapter,
    pool: SqlitePool,
    ws_hub: WsHub,
    notifications: NotificationService,
}

impl MqttBridge {
    pub fn new(
        adapter: MqttDeviceAdapter,
        pool: SqlitePool,
        ws_hub: WsHub,
        notifications: NotificationService,
    ) -> Self {
        Self {
            adapter,
            pool,
            ws_hub,
            notifications,
        }
    }

    pub fn spawn(self) {
        let watchdog = self.clone();
        tokio::spawn(async move { self.session_loop().await });
        tokio::spawn(async move { watchdog.watchdog_loop().await });
    }

    fn topics(&self) -> Vec<String> {
        let base = format!("{}/{}", self.adapter.config.topic_prefix, DEFAULT_DEVICE_ID);
        ["telemetry", "status", "ack"]
            .iter()
            .map(|c| format!("{}/{}", base, c))
            .collect()
    }

    async fn session_loop(&self) {
        // Pulihkan status verifikasi dari DB: bendera itu hanya pernah diisi
        // oleh uji koneksi yang berhasil, sehingga gerbang Hardware Mode tetap utuh.
        if let Ok(flag) =
            sqlx::query_scalar::<_, i64>("SELECT mqtt_verified FROM devices WHERE id = ?1")
                .bind(DEFAULT_DEVICE_ID)
                .fetch_one(&self.pool)
                .await
        {
            self.adapter.set_verified(flag == 1).await;
        }

        let opts = build_options(&self.adapter.config, "hub");
        let (client, mut eventloop) = AsyncClient::new(opts, 32);
        *self.adapter.client.write().await = Some(client.clone());
        let topics = self.topics();

        let mut backoff_secs: u64 = 1;
        let mut warn_next = true;

        loop {
            match eventloop.poll().await {
                Ok(Event::Incoming(Packet::ConnAck(_))) => {
                    backoff_secs = 1;
                    warn_next = true;
                    for topic in &topics {
                        if let Err(err) = client.subscribe(topic.as_str(), QoS::AtLeastOnce).await {
                            tracing::warn!(topic = %topic, error = %err, "Gagal subscribe topik MQTT");
                        }
                    }
                    tracing::info!(
                        broker = %format!("{}:{}", self.adapter.config.broker_host, self.adapter.config.broker_port),
                        "Terhubung ke broker MQTT"
                    );
                    if self.adapter.set_broker_connected(true).await {
                        self.reconcile().await;
                    }
                }
                Ok(Event::Incoming(Packet::Publish(p))) => self.handle_publish(&p).await,
                Ok(_) => {}
                Err(err) => {
                    if warn_next {
                        tracing::warn!(error = %err, "Koneksi MQTT terputus, mencoba ulang");
                        warn_next = false;
                    } else {
                        tracing::debug!(error = %err, "Koneksi MQTT terputus, mencoba ulang");
                    }
                    if self.adapter.set_broker_connected(false).await {
                        self.reconcile().await;
                    }
                    tokio::select! {
                        _ = self.adapter.reconnect.notified() => {}
                        _ = tokio::time::sleep(Duration::from_secs(backoff_secs)) => {}
                    }
                    backoff_secs = (backoff_secs * 2).min(30);
                }
            }
        }
    }

    async fn watchdog_loop(&self) {
        let mut ticker = tokio::time::interval(Duration::from_secs(5));
        ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            self.reconcile().await;
        }
    }

    async fn is_hardware(&self) -> bool {
        crate::models::get_primary_device(&self.pool)
            .await
            .map(|d| d.mode == DeviceMode::Hardware)
            .unwrap_or(false)
    }

    /// Sinkronkan `devices.connection_status` dengan kenyataan di lapangan.
    /// Hanya berjalan saat Hardware Mode; mode simulasi selalu dianggap online.
    async fn reconcile(&self) {
        if !self.is_hardware().await {
            return;
        }
        let online = self.adapter.device_is_online().await;
        let target = if online { "online" } else { "offline" };

        let current: Option<String> =
            sqlx::query_scalar("SELECT connection_status FROM devices WHERE id = ?1")
                .bind(DEFAULT_DEVICE_ID)
                .fetch_optional(&self.pool)
                .await
                .ok()
                .flatten();

        if current.as_deref() == Some(target) {
            return;
        }

        let now = Utc::now().to_rfc3339();
        let _ =
            sqlx::query("UPDATE devices SET connection_status = ?1, updated_at = ?2 WHERE id = ?3")
                .bind(target)
                .bind(&now)
                .bind(DEFAULT_DEVICE_ID)
                .execute(&self.pool)
                .await;

        if let Ok(device) = crate::models::get_primary_device(&self.pool).await {
            self.ws_hub.broadcast(WsEvent::DeviceStatus(device));
        }

        let (severity, status, title, message) = if online {
            (
                "info",
                "success",
                "Perangkat IoT Terhubung",
                "Telemetri MQTT diterima dan broker terhubung. Hardware Mode siap.",
            )
        } else {
            (
                "warning",
                "warning",
                "Perangkat IoT Terputus",
                "Broker MQTT atau telemetri perangkat tidak tersedia. Otomasi diblokir demi keselamatan.",
            )
        };
        let _ = self
            .notifications
            .create_notification(
                &self.pool,
                &self.ws_hub,
                DEFAULT_DEVICE_ID,
                severity,
                "device_status",
                title,
                message,
            )
            .await;
        let _ = self
            .notifications
            .record_activity(
                &self.pool,
                DEFAULT_DEVICE_ID,
                "device_status",
                status,
                title,
                message,
                false,
            )
            .await;
    }

    async fn handle_publish(&self, p: &Publish) {
        let topic = p.topic.as_str();
        let Some(channel) = channel_of(&self.adapter.config.topic_prefix, DEFAULT_DEVICE_ID, topic)
        else {
            return;
        };
        let body = String::from_utf8_lossy(&p.payload);
        match channel {
            "telemetry" => self.on_telemetry(&body).await,
            "status" => self.on_status(&body).await,
            "ack" => self.on_ack(&body).await,
            other => tracing::debug!(topic, channel = other, "Topik MQTT tak dikenal diabaikan"),
        }
    }

    async fn on_telemetry(&self, body: &str) {
        let parsed: TelemetryPayload = match serde_json::from_str(body) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, "Payload telemetry MQTT bukan JSON valid");
                return;
            }
        };
        if let Some(id) = &parsed.device_id {
            if id != DEFAULT_DEVICE_ID {
                tracing::warn!(device_id = %id, "Telemetri dari device_id tak dikenal diabaikan");
                return;
            }
        }
        if let Err(reason) = validate_telemetry(&parsed) {
            tracing::warn!(reason = %reason, "Telemetri MQTT ditolak karena nilai tak masuk akal");
            return;
        }

        let now = Utc::now();
        let telemetry = DeviceTelemetry {
            device_id: DEFAULT_DEVICE_ID.to_string(),
            temperature: parsed.temperature,
            ph: parsed.ph,
            water_level: parsed.water_level,
            turbidity: parsed.turbidity,
            dissolved_oxygen: parsed.dissolved_oxygen,
            leak_detected: parsed.leak_detected,
            sensor_error: parsed.sensor_error,
            drain_pump_active: parsed.drain_pump_active.unwrap_or(false),
            fill_pump_active: parsed.fill_pump_active.unwrap_or(false),
            is_simulated: false,
            recorded_at: now,
        };

        let mut s = self.adapter.state.write().await;
        s.latest_telemetry = Some(telemetry);
        s.last_telemetry_at = Some(now);
        s.telemetry_dirty = true;
        s.last_seen = now;
        if let Some(flag) = parsed.drain_pump_active {
            s.drain_pump_active = flag;
        }
        if let Some(flag) = parsed.fill_pump_active {
            s.fill_pump_active = flag;
        }
        // Telemetri adalah bukti terkuat bahwa perangkat hidup.
        if s.status_online == Some(false) {
            s.status_online = None;
        }
    }

    async fn on_status(&self, body: &str) {
        let Some(online) = parse_status(body) else {
            tracing::warn!(payload = %body, "Status perangkat MQTT tidak dikenali");
            return;
        };
        let mut s = self.adapter.state.write().await;
        s.status_online = Some(online);
        s.last_seen = Utc::now();
        tracing::info!(online, "Menerima status perangkat dari topik status");
    }

    async fn on_ack(&self, body: &str) {
        let ack: AckPayload = match serde_json::from_str(body) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, "Payload ack MQTT bukan JSON valid");
                return;
            }
        };
        let accepted = ack.accepted();
        let message = ack.message();
        let action = ack.action.unwrap_or_else(|| "perintah".to_string());
        let Some(command_id) = ack.command_id else {
            tracing::warn!(payload = %body, "Ack MQTT tanpa command_id tidak bisa dicocokkan");
            return;
        };

        {
            let mut s = self.adapter.state.write().await;
            if let Some(flag) = ack.drain_pump_active {
                s.drain_pump_active = flag;
            }
            if let Some(flag) = ack.fill_pump_active {
                s.fill_pump_active = flag;
            }
        }

        let waiter = self.adapter.pending.write().await.remove(&command_id);
        if let Some(tx) = waiter {
            let outcome = if accepted {
                AckOutcome::Accepted(message.clone())
            } else {
                AckOutcome::Rejected(message.clone())
            };
            let _ = tx.send(outcome);
            tracing::info!(command_id = %command_id, accepted, "Ack perangkat diterima");
            return;
        }

        // Tidak ada penunggu (ack terlambat / emergency stop) � catat langsung.
        if accepted {
            tracing::info!(command_id = %command_id, "Ack perangkat diterima tanpa penunggu");
            return;
        }
        let detail = if message.is_empty() {
            format!("Perangkat menolak {} tanpa keterangan.", action)
        } else {
            format!("Perangkat menolak {}: {}", action, message)
        };
        tracing::warn!(command_id = %command_id, detail = %detail, "Perangkat menolak perintah");
        let _ = self
            .notifications
            .create_notification(
                &self.pool,
                &self.ws_hub,
                DEFAULT_DEVICE_ID,
                "critical",
                "device_status",
                "Perintah Ditolak Perangkat",
                &detail,
            )
            .await;
        let _ = self
            .notifications
            .record_activity(
                &self.pool,
                DEFAULT_DEVICE_ID,
                "device_status",
                "failed",
                "Perintah Ditolak Perangkat",
                &detail,
                false,
            )
            .await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_of_mengambil_channel_dari_topik() {
        let prefix = "aquasense/devices";
        let id = "AQ-IOT-001";
        assert_eq!(
            channel_of(prefix, id, "aquasense/devices/AQ-IOT-001/telemetry"),
            Some("telemetry")
        );
        assert_eq!(
            channel_of(prefix, id, "aquasense/devices/AQ-IOT-001/ack"),
            Some("ack")
        );
        assert_eq!(
            channel_of(prefix, id, "aquasense/devices/AQ-IOT-001/status"),
            Some("status")
        );
        assert_eq!(
            channel_of(prefix, id, "aquasense/devices/AQ-IOT-001/cmd/feed"),
            Some("cmd")
        );
        assert_eq!(
            channel_of(prefix, id, "aquasense/other/AQ-IOT-001/telemetry"),
            None
        );
        assert_eq!(channel_of(prefix, id, "random/topic"), None);
    }

    #[test]
    fn parse_status_menerima_json_dan_teks() {
        assert_eq!(parse_status(r#"{"online":true}"#), Some(true));
        assert_eq!(parse_status(r#"{"online":false}"#), Some(false));
        assert_eq!(parse_status(r#"{"status":"offline"}"#), Some(false));
        assert_eq!(parse_status("online"), Some(true));
        assert_eq!(parse_status("OFFLINE"), Some(false));
        assert_eq!(parse_status("gagal baca sensor"), None);
    }

    fn payload(temperature: f64, ph: f64, level: f64) -> TelemetryPayload {
        TelemetryPayload {
            device_id: None,
            temperature,
            ph,
            water_level: level,
            turbidity: None,
            dissolved_oxygen: None,
            leak_detected: false,
            sensor_error: false,
            drain_pump_active: None,
            fill_pump_active: None,
        }
    }

    #[test]
    fn validasi_telemetry_menolak_nilai_tak_masuk_akal() {
        assert!(validate_telemetry(&payload(27.4, 7.2, 86.5)).is_ok());
        assert!(validate_telemetry(&payload(500.0, 7.2, 86.5)).is_err());
        assert!(validate_telemetry(&payload(27.4, 21.0, 86.5)).is_err());
        assert!(validate_telemetry(&payload(27.4, 7.2, 250.0)).is_err());
        assert!(validate_telemetry(&payload(f64::NAN, 7.2, 86.5)).is_err());
    }

    #[test]
    fn payload_telemetry_menghormati_field_opsional() {
        let raw = r#"{"temperature":27.4,"ph":7.2,"water_level":86.5,"turbidity":11.1}"#;
        let parsed: TelemetryPayload = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.turbidity, Some(11.1));
        assert_eq!(parsed.dissolved_oxygen, None);
        assert_eq!(parsed.drain_pump_active, None);
        assert_eq!(parsed.fill_pump_active, None);
        assert!(validate_telemetry(&parsed).is_ok());
    }

    #[test]
    fn ack_menerima_berapa_alias_field() {
        let a: AckPayload =
            serde_json::from_str(r#"{"command_id":"abc","accepted":false}"#).unwrap();
        assert!(!a.accepted());
        let b: AckPayload = serde_json::from_str(r#"{"commandId":"abc","ok":true}"#).unwrap();
        assert!(b.accepted());
        let c: AckPayload = serde_json::from_str(r#"{"command_id":"abc"}"#).unwrap();
        assert!(c.accepted());
        let d: AckPayload =
            serde_json::from_str(r#"{"command_id":"abc","reason":"mode darurat"}"#).unwrap();
        assert!(!d.accepted());
        assert_eq!(d.message(), "mode darurat");
    }
}
