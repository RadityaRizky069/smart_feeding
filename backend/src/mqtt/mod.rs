use crate::config::MqttConfig;
use crate::database::DEFAULT_DEVICE_ID;
use crate::device::{ActuatorAck, DeviceAdapter, DeviceHealth, DeviceTelemetry};
use aquasense_shared::{DeviceMode, MqttTestResponse};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS};
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
struct HardwareState {
    connected: bool,
    verified: bool,
    status_label: String,
    latest_telemetry: Option<DeviceTelemetry>,
    drain_pump_active: bool,
    fill_pump_active: bool,
    last_seen: DateTime<Utc>,
}

impl Default for HardwareState {
    fn default() -> Self {
        Self {
            connected: false,
            verified: false,
            status_label: "disconnected".to_string(),
            latest_telemetry: None,
            drain_pump_active: false,
            fill_pump_active: false,
            last_seen: Utc::now(),
        }
    }
}

/// Integrasi perangkat fisik via MQTT (rumqttc).
/// Kredensial hanya berasal dari environment variables di server.
#[derive(Clone)]
pub struct MqttDeviceAdapter {
    config: MqttConfig,
    state: Arc<RwLock<HardwareState>>,
    client: Arc<RwLock<Option<AsyncClient>>>,
}

impl MqttDeviceAdapter {
    pub fn new(config: MqttConfig) -> Self {
        Self {
            config,
            state: Arc::new(RwLock::new(HardwareState::default())),
            client: Arc::new(RwLock::new(None)),
        }
    }

    pub fn config(&self) -> &MqttConfig {
        &self.config
    }

    pub async fn status_info(&self) -> (bool, String) {
        let s = self.state.read().await;
        (s.verified, s.status_label.clone())
    }

    fn build_options(&self, suffix: &str) -> MqttOptions {
        let mut opts = MqttOptions::new(
            format!("{}-{}", self.config.client_id, suffix),
            self.config.broker_host.clone(),
            self.config.broker_port,
        );
        opts.set_keep_alive(Duration::from_secs(15));
        if let (Some(user), Some(pass)) = (&self.config.username, &self.config.password) {
            opts.set_credentials(user.clone(), pass.clone());
        }
        opts
    }

    /// Pengujian koneksi MQTT sebelum mengizinkan aktivasi Hardware Mode.
    pub async fn test_connection(&self) -> MqttTestResponse {
        let opts = self.build_options("probe");
        let (client, mut eventloop) = AsyncClient::new(opts, 8);

        let probe_result = tokio::time::timeout(Duration::from_secs(3), async {
            loop {
                match eventloop.poll().await {
                    Ok(Event::Incoming(Packet::ConnAck(_))) => return Ok(()),
                    Ok(_) => continue,
                    Err(e) => return Err(e.to_string()),
                }
            }
        })
        .await;

        let _ = client.disconnect().await;

        match probe_result {
            Ok(Ok(())) => {
                let mut s = self.state.write().await;
                s.connected = true;
                s.verified = true;
                s.status_label = "connected_verified".to_string();
                s.last_seen = Utc::now();
                MqttTestResponse {
                    connected: true,
                    verified: true,
                    message: format!(
                        "Koneksi ke broker MQTT {}:{} berhasil diverifikasi.",
                        self.config.broker_host, self.config.broker_port
                    ),
                }
            }
            Ok(Err(err)) => {
                let mut s = self.state.write().await;
                s.connected = false;
                s.verified = false;
                s.status_label = "connection_failed".to_string();
                MqttTestResponse {
                    connected: false,
                    verified: false,
                    message: format!(
                        "Gagal terhubung ke broker MQTT {}:{}: {}. Sistem tetap aman di Simulation Mode.",
                        self.config.broker_host, self.config.broker_port, err
                    ),
                }
            }
            Err(_) => {
                let mut s = self.state.write().await;
                s.connected = false;
                s.verified = false;
                s.status_label = "timeout".to_string();
                MqttTestResponse {
                    connected: false,
                    verified: false,
                    message: format!(
                        "Timeout menghubungkan ke broker MQTT {}:{}. Pastikan broker aktif sebelum mengaktifkan Hardware Mode.",
                        self.config.broker_host, self.config.broker_port
                    ),
                }
            }
        }
    }

    async fn publish_command(
        &self,
        subtopic: &str,
        payload: serde_json::Value,
    ) -> anyhow::Result<()> {
        let guard = self.client.read().await;
        let client = guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Klien MQTT belum terhubung ke perangkat fisik"))?;
        let topic = format!(
            "{}/{}/cmd/{}",
            self.config.topic_prefix, DEFAULT_DEVICE_ID, subtopic
        );
        client
            .publish(topic, QoS::AtLeastOnce, false, payload.to_string())
            .await?;
        Ok(())
    }
}

#[async_trait]
impl DeviceAdapter for MqttDeviceAdapter {
    async fn read_telemetry(&self) -> anyhow::Result<DeviceTelemetry> {
        let s = self.state.read().await;
        s.latest_telemetry.clone().ok_or_else(|| {
            anyhow::anyhow!("Belum ada data telemetri yang diterima dari perangkat MQTT")
        })
    }

    async fn execute_feeding(
        &self,
        command_id: &str,
        portion_grams: f64,
    ) -> anyhow::Result<ActuatorAck> {
        let s = self.state.read().await;
        if !s.connected || !s.verified {
            anyhow::bail!("Perangkat MQTT belum terverifikasi atau offline.");
        }
        drop(s);

        self.publish_command(
            "feed",
            json!({
                "command_id": command_id,
                "portion_grams": portion_grams,
                "timestamp": Utc::now().to_rfc3339()
            }),
        )
        .await?;

        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!(
                "Perintah pakan {:.1} g dikirim ke broker MQTT (menunggu konfirmasi perangkat).",
                portion_grams
            ),
        })
    }

    async fn set_drain_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        let s = self.state.read().await;
        if !s.connected || !s.verified {
            anyhow::bail!("Perangkat MQTT belum terverifikasi atau offline.");
        }
        if active && s.fill_pump_active {
            anyhow::bail!("Safety interlock: pompa isi masih aktif.");
        }
        drop(s);

        self.publish_command(
            "drain_pump",
            json!({
                "command_id": command_id,
                "active": active,
                "timestamp": Utc::now().to_rfc3339()
            }),
        )
        .await?;

        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!(
                "Perintah pompa kuras ({}) dikirim via MQTT.",
                if active { "ON" } else { "OFF" }
            ),
        })
    }

    async fn set_fill_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        let s = self.state.read().await;
        if !s.connected || !s.verified {
            anyhow::bail!("Perangkat MQTT belum terverifikasi atau offline.");
        }
        if active && s.drain_pump_active {
            anyhow::bail!("Safety interlock: pompa kuras masih aktif.");
        }
        drop(s);

        self.publish_command(
            "fill_pump",
            json!({
                "command_id": command_id,
                "active": active,
                "timestamp": Utc::now().to_rfc3339()
            }),
        )
        .await?;

        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: false,
            message: format!(
                "Perintah pompa isi ({}) dikirim via MQTT.",
                if active { "ON" } else { "OFF" }
            ),
        })
    }

    async fn emergency_stop(&self) -> anyhow::Result<()> {
        let _ = self
            .publish_command(
                "emergency_stop",
                json!({ "stop": true, "timestamp": Utc::now().to_rfc3339() }),
            )
            .await;
        let mut s = self.state.write().await;
        s.drain_pump_active = false;
        s.fill_pump_active = false;
        Ok(())
    }

    async fn health(&self) -> DeviceHealth {
        let s = self.state.read().await;
        DeviceHealth {
            online: s.connected && s.verified,
            mode: DeviceMode::Hardware,
            mqtt_status: s.status_label.clone(),
            drain_pump_ready: s.connected && s.verified,
            fill_pump_ready: s.connected && s.verified,
            feeder_ready: s.connected && s.verified,
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            last_seen: s.last_seen,
        }
    }

    fn mode(&self) -> DeviceMode {
        DeviceMode::Hardware
    }
}
