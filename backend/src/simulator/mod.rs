use crate::database::DEFAULT_DEVICE_ID;
use crate::device::{ActuatorAck, DeviceAdapter, DeviceHealth, DeviceTelemetry};
use aquasense_shared::DeviceMode;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct SimState {
    pub tick: u64,
    pub temperature: f64,
    pub ph: f64,
    pub water_level: f64,
    pub turbidity: f64,
    pub dissolved_oxygen: f64,
    pub online: bool,
    pub leak_detected: bool,
    pub sensor_error: bool,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub feeding_active: bool,
    pub last_seen: DateTime<Utc>,
}

impl Default for SimState {
    fn default() -> Self {
        Self {
            tick: 0,
            temperature: 27.3,
            ph: 7.18,
            water_level: 86.5,
            turbidity: 11.2,
            dissolved_oxygen: 7.48,
            online: true,
            leak_detected: false,
            sensor_error: false,
            drain_pump_active: false,
            fill_pump_active: false,
            feeding_active: false,
            last_seen: Utc::now(),
        }
    }
}

#[derive(Clone)]
pub struct SimulatorAdapter {
    state: Arc<RwLock<SimState>>,
}

impl SimulatorAdapter {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(SimState::default())),
        }
    }

    /// Memajukan state simulasi secara konsisten dengan fisika akuarium
    /// dan status pompa/feeder saat ini.
    pub async fn step(&self) -> DeviceTelemetry {
        let mut s = self.state.write().await;
        s.tick = s.tick.wrapping_add(1);
        let t = s.tick as f64;

        // Smooth natural drift for temperature, pH, dissolved oxygen
        let target_temp = 27.25 + (t * 0.08).sin() * 0.32 + (t * 0.023).cos() * 0.12;
        s.temperature += (target_temp - s.temperature) * 0.18;

        let target_ph = 7.16 + (t * 0.05).cos() * 0.09;
        s.ph += (target_ph - s.ph) * 0.15;

        let target_do = 7.45 + (t * 0.06).sin() * 0.18;
        s.dissolved_oxygen += (target_do - s.dissolved_oxygen) * 0.18;

        // Consistent water level physics based on pump state
        if s.drain_pump_active && !s.fill_pump_active {
            // Draining smoothly: ~2.8% per second (called every ~2s -> 4.5% per tick or step)
            s.water_level = (s.water_level - 3.6).max(20.0);
        } else if s.fill_pump_active && !s.drain_pump_active {
            // Filling smoothly with slightly cooler fresh water
            s.water_level = (s.water_level + 3.6).min(98.0);
            s.temperature = (s.temperature - 0.03).max(25.2);
            s.turbidity = (s.turbidity - 0.35).max(5.5);
        } else {
            // Very gentle evaporation + slight ripple noise
            let ripple = (t * 0.11).sin() * 0.03;
            s.water_level = (s.water_level - 0.002 + ripple).clamp(50.0, 96.0);
        }

        // Turbidity settles slowly after feeding
        if s.feeding_active {
            s.turbidity = (s.turbidity + 0.45).min(24.0);
        } else {
            let base_turb = 10.8 + (t * 0.04).sin() * 0.8;
            s.turbidity += (base_turb - s.turbidity) * 0.08;
        }

        s.last_seen = Utc::now();

        DeviceTelemetry {
            device_id: DEFAULT_DEVICE_ID.to_string(),
            temperature: (s.temperature * 100.0).round() / 100.0,
            ph: (s.ph * 100.0).round() / 100.0,
            water_level: (s.water_level * 10.0).round() / 10.0,
            turbidity: Some((s.turbidity * 10.0).round() / 10.0),
            dissolved_oxygen: Some((s.dissolved_oxygen * 100.0).round() / 100.0),
            leak_detected: s.leak_detected,
            sensor_error: s.sensor_error,
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            is_simulated: true,
            recorded_at: s.last_seen,
        }
    }

    pub async fn reset(&self) -> DeviceTelemetry {
        let mut s = self.state.write().await;
        *s = SimState::default();
        DeviceTelemetry {
            device_id: DEFAULT_DEVICE_ID.to_string(),
            temperature: s.temperature,
            ph: s.ph,
            water_level: s.water_level,
            turbidity: Some(s.turbidity),
            dissolved_oxygen: Some(s.dissolved_oxygen),
            leak_detected: s.leak_detected,
            sensor_error: s.sensor_error,
            drain_pump_active: false,
            fill_pump_active: false,
            is_simulated: true,
            recorded_at: s.last_seen,
        }
    }

    pub async fn set_feeding_active(&self, active: bool) {
        let mut s = self.state.write().await;
        s.feeding_active = active;
    }

    #[allow(dead_code)]
    pub async fn snapshot(&self) -> SimState {
        self.state.read().await.clone()
    }
}

#[async_trait]
impl DeviceAdapter for SimulatorAdapter {
    async fn read_telemetry(&self) -> anyhow::Result<DeviceTelemetry> {
        let s = self.state.read().await;
        Ok(DeviceTelemetry {
            device_id: DEFAULT_DEVICE_ID.to_string(),
            temperature: (s.temperature * 100.0).round() / 100.0,
            ph: (s.ph * 100.0).round() / 100.0,
            water_level: (s.water_level * 10.0).round() / 10.0,
            turbidity: Some((s.turbidity * 10.0).round() / 10.0),
            dissolved_oxygen: Some((s.dissolved_oxygen * 100.0).round() / 100.0),
            leak_detected: s.leak_detected,
            sensor_error: s.sensor_error,
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            is_simulated: true,
            recorded_at: s.last_seen,
        })
    }

    async fn execute_feeding(
        &self,
        command_id: &str,
        portion_grams: f64,
    ) -> anyhow::Result<ActuatorAck> {
        {
            let mut s = self.state.write().await;
            s.feeding_active = true;
            s.turbidity = (s.turbidity + 0.9).min(24.0);
        }
        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: true,
            message: format!(
                "SIMULASI: Feeder mengeksekusi pemberian pakan {:.1} g (tidak mengirim ke perangkat fisik).",
                portion_grams
            ),
        })
    }

    async fn set_drain_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        let mut s = self.state.write().await;
        if active && s.fill_pump_active {
            anyhow::bail!("Safety interlock: pompa pengisian masih aktif, tidak boleh menjalankan pompa kuras bersamaan.");
        }
        s.drain_pump_active = active;
        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: true,
            message: format!(
                "SIMULASI: Pompa kuras {}",
                if active { "diaktifkan" } else { "dimatikan" }
            ),
        })
    }

    async fn set_fill_pump(&self, command_id: &str, active: bool) -> anyhow::Result<ActuatorAck> {
        let mut s = self.state.write().await;
        if active && s.drain_pump_active {
            anyhow::bail!("Safety interlock: pompa kuras masih aktif, tidak boleh menjalankan pompa isi bersamaan.");
        }
        s.fill_pump_active = active;
        Ok(ActuatorAck {
            command_id: command_id.to_string(),
            accepted: true,
            is_simulated: true,
            message: format!(
                "SIMULASI: Pompa isi {}",
                if active { "diaktifkan" } else { "dimatikan" }
            ),
        })
    }

    async fn emergency_stop(&self) -> anyhow::Result<()> {
        let mut s = self.state.write().await;
        s.drain_pump_active = false;
        s.fill_pump_active = false;
        s.feeding_active = false;
        Ok(())
    }

    async fn health(&self) -> DeviceHealth {
        let s = self.state.read().await;
        DeviceHealth {
            online: s.online,
            mode: DeviceMode::Simulation,
            mqtt_status: "standby_simulation".to_string(),
            drain_pump_ready: true,
            fill_pump_ready: true,
            feeder_ready: !s.feeding_active,
            drain_pump_active: s.drain_pump_active,
            fill_pump_active: s.fill_pump_active,
            last_seen: s.last_seen,
        }
    }

    fn mode(&self) -> DeviceMode {
        DeviceMode::Simulation
    }
}
