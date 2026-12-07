use aquasense_shared::DeviceMode;
use async_trait::async_trait;
use chrono::{DateTime, Utc};

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DeviceTelemetry {
    pub device_id: String,
    pub temperature: f64,
    pub ph: f64,
    pub water_level: f64,
    pub turbidity: Option<f64>,
    pub dissolved_oxygen: Option<f64>,
    pub leak_detected: bool,
    pub sensor_error: bool,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub is_simulated: bool,
    pub recorded_at: DateTime<Utc>,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct ActuatorAck {
    pub command_id: String,
    pub accepted: bool,
    pub is_simulated: bool,
    pub message: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct DeviceHealth {
    pub online: bool,
    pub mode: DeviceMode,
    pub mqtt_status: String,
    pub drain_pump_ready: bool,
    pub fill_pump_ready: bool,
    pub feeder_ready: bool,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub last_seen: DateTime<Utc>,
}

/// Abstraksi perangkat IoT agar sistem dapat berpindah dengan aman
/// antara Simulation Mode dan Hardware Mode (MQTT).
#[async_trait]
pub trait DeviceAdapter: Send + Sync {
    async fn read_telemetry(&self) -> anyhow::Result<DeviceTelemetry>;
    async fn execute_feeding(
        &self,
        command_id: &str,
        portion_grams: f64,
    ) -> anyhow::Result<ActuatorAck>;
    async fn set_drain_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck>;
    async fn set_fill_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck>;
    async fn emergency_stop(&self) -> anyhow::Result<()>;
    async fn health(&self) -> DeviceHealth;
    fn mode(&self) -> DeviceMode;
}
