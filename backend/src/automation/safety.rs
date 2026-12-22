use aquasense_shared::{
    FeedingRunState, SensorReading, SystemSettings, UpdateSettingsRequest, WaterChangeState,
};
use chrono::{DateTime, Duration, Utc};

/// Maksimum usia pembacaan sensor agar dianggap valid & segar untuk otomasi keselamatan.
pub const MAX_SENSOR_FRESHNESS_SECS: i64 = 30;

#[derive(Debug, Clone)]
pub struct WaterChangePreCheckInput {
    pub device_online: bool,
    pub latest_reading: Option<SensorReading>,
    pub now: DateTime<Utc>,
    pub drain_pump_ready: bool,
    pub fill_pump_ready: bool,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub feeding_state: FeedingRunState,
    pub current_water_change_state: WaterChangeState,
    pub target_level: f64,
    pub target_change_percent: f64,
    pub safety_min: f64,
    pub safety_max: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WaterChangePlan {
    pub initial_level: f64,
    pub drain_stop_level: f64,
    pub target_fill_level: f64,
}

/// Validasi keselamatan komprehensif di backend SEBELUM proses pergantian air dimulai.
pub fn validate_water_change_precheck(
    input: &WaterChangePreCheckInput,
) -> Result<WaterChangePlan, String> {
    if input.current_water_change_state.is_active() {
        return Err("Proses pergantian air sudah sedang berjalan.".to_string());
    }

    if !input.device_online {
        return Err(
            "Perangkat IoT sedang offline. Proses pergantian air tidak dapat dimulai.".to_string(),
        );
    }

    let reading = input.latest_reading.as_ref().ok_or_else(|| {
        "Pembacaan sensor level air tidak tersedia. Batalkan demi keselamatan.".to_string()
    })?;

    let age = input.now - reading.recorded_at;
    if age > Duration::seconds(MAX_SENSOR_FRESHNESS_SECS) {
        return Err(format!(
            "Data sensor level air sudah usang ({} detik). Diperlukan data terbaru (< {} detik).",
            age.num_seconds(),
            MAX_SENSOR_FRESHNESS_SECS
        ));
    }

    if reading.sensor_error {
        return Err("Sensor melaporkan kondisi error. Periksa sensor sebelum memulai.".to_string());
    }

    if reading.leak_detected {
        return Err(
            "Terdeteksi indikasi kebocoran air! Semua operasi pompa diblokir demi keselamatan."
                .to_string(),
        );
    }

    if !input.drain_pump_ready || !input.fill_pump_ready {
        return Err("Pompa kuras atau pompa isi belum dalam kondisi siap.".to_string());
    }

    if input.drain_pump_active || input.fill_pump_active {
        return Err(
            "Interlock aktif: salah satu pompa masih menyala. Hentikan pompa terlebih dahulu."
                .to_string(),
        );
    }

    if input.feeding_state == FeedingRunState::Feeding {
        return Err(
            "Proses pemberian pakan sedang berjalan. Tunggu hingga selesai sebelum mengganti air."
                .to_string(),
        );
    }

    if input.safety_min < 15.0 || input.safety_max > 98.0 || input.safety_min >= input.safety_max {
        return Err("Konfigurasi batas minimum/maksimum keselamatan air tidak valid.".to_string());
    }

    if input.target_change_percent < 5.0 || input.target_change_percent > 50.0 {
        return Err(
            "Target pergantian air harus berada di antara 5% hingga 50% per siklus.".to_string(),
        );
    }

    if input.target_level <= input.safety_min || input.target_level > input.safety_max {
        return Err(format!(
            "Target level air ({:.1}%) harus berada dalam batas keselamatan ({:.1}% – {:.1}%).",
            input.target_level, input.safety_min, input.safety_max
        ));
    }

    let drain_stop_level =
        (reading.water_level - input.target_change_percent).max(input.safety_min);
    if drain_stop_level >= reading.water_level - 1.0 {
        return Err(format!(
            "Level air saat ini ({:.1}%) sudah terlalu dekat dengan batas aman minimum ({:.1}%).",
            reading.water_level, input.safety_min
        ));
    }

    if input.target_level < drain_stop_level {
        return Err(format!(
            "Target level air ({:.1}%) tidak boleh lebih rendah dari level berhenti kuras ({:.1}%).",
            input.target_level, drain_stop_level
        ));
    }

    Ok(WaterChangePlan {
        initial_level: reading.water_level,
        drain_stop_level: (drain_stop_level * 10.0).round() / 10.0,
        target_fill_level: (input.target_level * 10.0).round() / 10.0,
    })
}

#[derive(Debug, Clone)]
pub struct RuntimeSafetyInput {
    pub device_online: bool,
    pub reading: Option<SensorReading>,
    pub now: DateTime<Utc>,
    pub elapsed_secs: i64,
    pub max_duration_secs: i64,
    pub drain_pump_active: bool,
    pub fill_pump_active: bool,
    pub safety_min: f64,
    pub safety_max: f64,
    pub state: WaterChangeState,
}

/// Validasi keselamatan kontinyu SELAMA proses pergantian air berlangsung.
pub fn validate_water_change_runtime(input: &RuntimeSafetyInput) -> Result<(), String> {
    if input.drain_pump_active && input.fill_pump_active {
        return Err(
            "Pelanggaran interlock: pompa kuras dan pompa isi terdeteksi aktif bersamaan!"
                .to_string(),
        );
    }

    if input.elapsed_secs > input.max_duration_secs {
        return Err(format!(
            "Timeout keselamatan tercapai ({} detik > batas {} detik). Pompa dihentikan paksa.",
            input.elapsed_secs, input.max_duration_secs
        ));
    }

    if !input.device_online {
        return Err(
            "Koneksi perangkat terputus saat pergantian air berlangsung. Pompa dihentikan."
                .to_string(),
        );
    }

    let reading = input.reading.as_ref().ok_or_else(|| {
        "Sensor level air tidak terbaca saat proses berjalan. Pompa dihentikan.".to_string()
    })?;

    let age = input.now - reading.recorded_at;
    if age > Duration::seconds(MAX_SENSOR_FRESHNESS_SECS) {
        return Err(
            "Pembacaan sensor kehilangan pembaruan (stale) selama proses berjalan.".to_string(),
        );
    }

    if reading.sensor_error {
        return Err("Sensor mengalami error selama pergantian air. Proses dibatalkan.".to_string());
    }

    if reading.leak_detected {
        return Err(
            "Indikasi kebocoran terdeteksi saat pergantian air! Semua pompa dimatikan segera."
                .to_string(),
        );
    }

    if input.state == WaterChangeState::Draining && reading.water_level < input.safety_min - 2.0 {
        return Err(format!(
            "Level air turun di bawah batas keselamatan minimum ({:.1}% < {:.1}%).",
            reading.water_level, input.safety_min
        ));
    }

    if input.state == WaterChangeState::Filling && reading.water_level > input.safety_max + 1.0 {
        return Err(format!(
            "Level air melampaui batas keselamatan maksimum ({:.1}% > {:.1}%). Pencegahan luapan aktif.",
            reading.water_level, input.safety_max
        ));
    }

    Ok(())
}

#[derive(Debug, Clone)]
pub struct FeedingSafetyInput {
    pub device_online: bool,
    pub feeder_ready: bool,
    pub current_feeding_state: FeedingRunState,
    pub water_change_state: WaterChangeState,
    pub today_count: i64,
    pub max_per_day: i32,
    pub seconds_since_last_feed: Option<i64>,
    pub cooldown_secs: i32,
    pub portion_grams: f64,
}

/// Validasi keselamatan & pembatasan perintah pemberian pakan di backend.
pub fn validate_feeding_command(input: &FeedingSafetyInput) -> Result<(), String> {
    if !input.device_online {
        return Err("Perangkat sedang offline. Perintah pemberian pakan dibatalkan.".to_string());
    }
    if !input.feeder_ready || input.current_feeding_state == FeedingRunState::Feeding {
        return Err("Feeder sedang menjalankan perintah pemberian pakan.".to_string());
    }
    if input.water_change_state.is_active() {
        return Err(
            "Tidak dapat memberi pakan saat proses pergantian air sedang berlangsung.".to_string(),
        );
    }
    if input.portion_grams <= 0.0 || input.portion_grams > 50.0 {
        return Err("Jumlah porsi pakan harus antara 0.1 gram hingga 50.0 gram.".to_string());
    }
    if input.today_count >= input.max_per_day as i64 {
        return Err(format!(
            "Batas maksimum pemberian pakan harian ({}x/hari) telah tercapai.",
            input.max_per_day
        ));
    }
    if let Some(elapsed) = input.seconds_since_last_feed {
        if elapsed < input.cooldown_secs as i64 {
            let wait = input.cooldown_secs as i64 - elapsed;
            return Err(format!(
                "Cooldown feeder aktif. Tunggu {} detik sebelum perintah berikutnya.",
                wait
            ));
        }
    }
    Ok(())
}

/// Validasi input pengaturan sistem sebelum disimpan ke database.
pub fn validate_settings(req: &UpdateSettingsRequest) -> Result<(), String> {
    if req.aquarium_name.trim().is_empty() || req.aquarium_name.len() > 80 {
        return Err("Nama akuarium harus diisi (maksimal 80 karakter).".to_string());
    }
    if req.fish_count < 0 || req.fish_count > 500 {
        return Err("Jumlah ikan harus antara 0 hingga 500.".to_string());
    }
    if req.temp_min < 10.0 || req.temp_max > 40.0 || req.temp_min >= req.temp_max {
        return Err("Rentang suhu tidak valid (min < max, antara 10°C – 40°C).".to_string());
    }
    if req.ph_min < 4.0 || req.ph_max > 10.0 || req.ph_min >= req.ph_max {
        return Err("Rentang pH tidak valid (min < max, antara 4.0 – 10.0).".to_string());
    }
    if req.water_level_min < 20.0
        || req.water_level_max > 100.0
        || req.water_level_min >= req.water_level_max
    {
        return Err("Rentang ambang batas level air tidak valid.".to_string());
    }
    if req.default_feeding_grams <= 0.0 || req.default_feeding_grams > 50.0 {
        return Err("Porsi pakan default harus antara 0.1 g – 50.0 g.".to_string());
    }
    if req.max_feedings_per_day < 1 || req.max_feedings_per_day > 24 {
        return Err("Maksimal pemberian pakan per hari harus antara 1 – 24.".to_string());
    }
    if req.feeding_cooldown_secs < 5 || req.feeding_cooldown_secs > 3600 {
        return Err("Cooldown pemberian pakan harus antara 5 – 3600 detik.".to_string());
    }
    if req.water_safety_min < 20.0
        || req.water_safety_max > 98.0
        || req.water_safety_min >= req.water_safety_max
    {
        return Err("Batas keselamatan minimum/maksimum air tidak valid.".to_string());
    }
    if req.water_target_level <= req.water_safety_min
        || req.water_target_level > req.water_safety_max
    {
        return Err("Target level air harus berada di antara batas keselamatan air.".to_string());
    }
    if req.water_change_percent < 5.0 || req.water_change_percent > 50.0 {
        return Err("Persentase pergantian air harus antara 5% – 50%.".to_string());
    }
    if req.water_max_duration_secs < 30 || req.water_max_duration_secs > 1800 {
        return Err("Durasi maksimum pergantian air harus antara 30 – 1800 detik.".to_string());
    }
    if !matches!(req.theme.as_str(), "dark" | "light") {
        return Err("Tema hanya mendukung 'dark' atau 'light'.".to_string());
    }
    Ok(())
}

/// Validasi format jam HH:MM
pub fn validate_time_hhmm(time_hhmm: &str) -> Result<(), String> {
    let parts: Vec<&str> = time_hhmm.split(':').collect();
    if parts.len() != 2 {
        return Err("Format waktu harus HH:MM (contoh 07:30).".to_string());
    }
    let h: u32 = parts[0]
        .parse()
        .map_err(|_| "Jam pada format waktu tidak valid.".to_string())?;
    let m: u32 = parts[1]
        .parse()
        .map_err(|_| "Menit pada format waktu tidak valid.".to_string())?;
    if h > 23 || m > 59 {
        return Err("Jam harus 00–23 dan menit 00–59.".to_string());
    }
    Ok(())
}

#[allow(dead_code)]
pub fn check_settings_consistency(settings: &SystemSettings) -> bool {
    settings.temp_min < settings.temp_max
        && settings.ph_min < settings.ph_max
        && settings.water_safety_min < settings.water_target_level
        && settings.water_target_level <= settings.water_safety_max
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_reading(now: DateTime<Utc>) -> SensorReading {
        SensorReading {
            id: 1,
            device_id: "AQ-IOT-001".to_string(),
            temperature: 27.2,
            ph: 7.2,
            water_level: 86.0,
            turbidity: Some(11.0),
            dissolved_oxygen: Some(7.5),
            leak_detected: false,
            sensor_error: false,
            is_simulated: true,
            recorded_at: now,
        }
    }

    fn base_precheck(now: DateTime<Utc>) -> WaterChangePreCheckInput {
        WaterChangePreCheckInput {
            device_online: true,
            latest_reading: Some(sample_reading(now)),
            now,
            drain_pump_ready: true,
            fill_pump_ready: true,
            drain_pump_active: false,
            fill_pump_active: false,
            feeding_state: FeedingRunState::Idle,
            current_water_change_state: WaterChangeState::Idle,
            target_level: 88.0,
            target_change_percent: 25.0,
            safety_min: 45.0,
            safety_max: 95.0,
        }
    }

    #[test]
    fn water_change_precheck_passes_for_healthy_state() {
        let now = Utc::now();
        let input = base_precheck(now);
        let plan = validate_water_change_precheck(&input).expect("should pass");
        assert_eq!(plan.initial_level, 86.0);
        assert_eq!(plan.drain_stop_level, 61.0);
        assert_eq!(plan.target_fill_level, 88.0);
    }

    #[test]
    fn water_change_precheck_blocks_when_leak_detected() {
        let now = Utc::now();
        let mut input = base_precheck(now);
        input.latest_reading.as_mut().unwrap().leak_detected = true;
        let err = validate_water_change_precheck(&input).unwrap_err();
        assert!(err.contains("kebocoran"));
    }

    #[test]
    fn water_change_precheck_blocks_stale_sensor() {
        let now = Utc::now();
        let mut input = base_precheck(now);
        input.latest_reading.as_mut().unwrap().recorded_at = now - Duration::seconds(60);
        let err = validate_water_change_precheck(&input).unwrap_err();
        assert!(err.contains("usang"));
    }

    #[test]
    fn water_change_precheck_blocks_during_feeding() {
        let now = Utc::now();
        let mut input = base_precheck(now);
        input.feeding_state = FeedingRunState::Feeding;
        let err = validate_water_change_precheck(&input).unwrap_err();
        assert!(err.contains("pakan"));
    }

    #[test]
    fn water_change_precheck_rejects_target_below_drain_stop() {
        let now = Utc::now();
        let mut input = base_precheck(now);
        // initial 86%, change 25% → drain_stop 61%; target 55% berada di bawahnya.
        input.target_level = 55.0;
        let err = validate_water_change_precheck(&input).unwrap_err();
        assert!(err.contains("berhenti kuras"));
    }

    #[test]
    fn water_change_precheck_accepts_target_equal_to_drain_stop() {
        let now = Utc::now();
        let mut input = base_precheck(now);
        input.target_level = 61.0;
        let plan = validate_water_change_precheck(&input).expect("target == drain_stop valid");
        assert_eq!(plan.drain_stop_level, 61.0);
        assert_eq!(plan.target_fill_level, 61.0);
    }

    #[test]
    fn water_change_runtime_blocks_simultaneous_pumps() {
        let now = Utc::now();
        let input = RuntimeSafetyInput {
            device_online: true,
            reading: Some(sample_reading(now)),
            now,
            elapsed_secs: 10,
            max_duration_secs: 180,
            drain_pump_active: true,
            fill_pump_active: true,
            safety_min: 45.0,
            safety_max: 95.0,
            state: WaterChangeState::Draining,
        };
        let err = validate_water_change_runtime(&input).unwrap_err();
        assert!(err.contains("bersamaan"));
    }

    #[test]
    fn water_change_runtime_enforces_timeout() {
        let now = Utc::now();
        let input = RuntimeSafetyInput {
            device_online: true,
            reading: Some(sample_reading(now)),
            now,
            elapsed_secs: 200,
            max_duration_secs: 180,
            drain_pump_active: true,
            fill_pump_active: false,
            safety_min: 45.0,
            safety_max: 95.0,
            state: WaterChangeState::Draining,
        };
        let err = validate_water_change_runtime(&input).unwrap_err();
        assert!(err.contains("Timeout"));
    }

    #[test]
    fn feeding_safety_enforces_daily_limit_and_cooldown() {
        let mut input = FeedingSafetyInput {
            device_online: true,
            feeder_ready: true,
            current_feeding_state: FeedingRunState::Idle,
            water_change_state: WaterChangeState::Idle,
            today_count: 2,
            max_per_day: 6,
            seconds_since_last_feed: Some(10),
            cooldown_secs: 30,
            portion_grams: 3.5,
        };
        assert!(validate_feeding_command(&input)
            .unwrap_err()
            .contains("Cooldown"));

        input.seconds_since_last_feed = Some(60);
        input.today_count = 6;
        assert!(validate_feeding_command(&input)
            .unwrap_err()
            .contains("maksimum"));

        input.today_count = 3;
        assert!(validate_feeding_command(&input).is_ok());
    }

    #[test]
    fn time_hhmm_validation_works() {
        assert!(validate_time_hhmm("07:00").is_ok());
        assert!(validate_time_hhmm("23:59").is_ok());
        assert!(validate_time_hhmm("24:00").is_err());
        assert!(validate_time_hhmm("12:60").is_err());
        assert!(validate_time_hhmm("bad").is_err());
    }
}
