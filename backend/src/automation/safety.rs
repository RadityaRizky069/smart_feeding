use aquasense_shared::{FeedingRunState, UpdateSettingsRequest, WaterChangeState};
pub const MAX_SENSOR_FRESHNESS_SECS: i64 = 60;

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

#[cfg(test)]
mod tests {
    use super::*;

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
