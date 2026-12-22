use crate::config::AppConfig;
use crate::services::auth::hash_password;
use anyhow::Context;
use chrono::{Duration, Utc};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    SqlitePool,
};
use std::path::Path;
use std::str::FromStr;
use std::time::Duration as StdDuration;
use uuid::Uuid;

pub const DEFAULT_DEVICE_ID: &str = "AQ-IOT-001";

pub async fn init_pool(config: &AppConfig) -> anyhow::Result<SqlitePool> {
    let database_url = &config.database_url;
    if let Some(file_part) = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))
    {
        let clean_path = file_part.split('?').next().unwrap_or(file_part);
        if !clean_path.is_empty() && clean_path != ":memory:" {
            if let Some(parent) = Path::new(clean_path).parent() {
                if !parent.as_os_str().is_empty() {
                    tokio::fs::create_dir_all(parent).await.with_context(|| {
                        format!("Gagal membuat direktori database {:?}", parent)
                    })?;
                }
            }
        }
    }

    // `busy_timeout` diterapkan pada opsi koneksi agar berlaku untuk SELURUH
    // koneksi di pool, bukan hanya satu koneksi yang kebetulan menjalankan PRAGMA.
    let options = SqliteConnectOptions::from_str(database_url)
        .with_context(|| format!("URL database SQLite tidak valid: {}", database_url))?
        .busy_timeout(StdDuration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await
        .with_context(|| format!("Gagal terhubung ke database SQLite: {}", database_url))?;

    sqlx::query("PRAGMA busy_timeout = 5000;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA foreign_keys = ON;")
        .execute(&pool)
        .await?;
    sqlx::query("PRAGMA journal_mode = WAL;")
        .execute(&pool)
        .await?;

    run_migrations(&pool, config.mqtt.device_sim_enabled).await?;
    Ok(pool)
}

pub async fn run_migrations(pool: &SqlitePool, device_sim_enabled: bool) -> anyhow::Result<()> {
    let m1 = include_str!("../../../migrations/001_initial.sql");
    let m2 = include_str!("../../../migrations/002_sensor_data.sql");
    let m3 = include_str!("../../../migrations/003_automation.sql");
    let m4 = include_str!("../../../migrations/004_aquascape.sql");

    for (idx, sql) in [m1, m2, m3, m4].iter().enumerate() {
        sqlx::raw_sql(sql)
            .execute(pool)
            .await
            .with_context(|| format!("Gagal menjalankan migrasi #{}", idx + 1))?;
    }

    // 005 — simulator perangkat virtual. ALTER TABLE tidak idempoten, jadi kolomnya
    // hanya ditambahkan saat belum ada; nilainya sekali diisi dari environment.
    let has_sim_column = sqlx::query_scalar::<_, String>(
        "SELECT name FROM pragma_table_info('devices') WHERE name = 'sim_device_enabled'",
    )
    .fetch_optional(pool)
    .await?
    .is_some();

    if !has_sim_column {
        sqlx::query("ALTER TABLE devices ADD COLUMN sim_device_enabled INTEGER NOT NULL DEFAULT 0")
            .execute(pool)
            .await
            .context("Gagal menambahkan kolom devices.sim_device_enabled")?;
        sqlx::query("UPDATE devices SET sim_device_enabled = ?1")
            .bind(if device_sim_enabled { 1 } else { 0 })
            .execute(pool)
            .await?;
        tracing::info!(
            enabled = device_sim_enabled,
            "Kolom devices.sim_device_enabled ditambahkan, diisi dari environment"
        );
    }

    Ok(())
}

pub async fn seed_demo_data(pool: &SqlitePool, config: &AppConfig) -> anyhow::Result<()> {
    let now = Utc::now();
    let now_str = now.to_rfc3339();

    // 1. Seed default user from environment config
    let existing_user: Option<(String,)> =
        sqlx::query_as("SELECT id FROM users WHERE username = ?1")
            .bind(&config.demo_username)
            .fetch_optional(pool)
            .await?;

    if existing_user.is_none() {
        let salt = Uuid::new_v4().to_string();
        let pwd_hash = hash_password(&config.demo_password, &salt);
        sqlx::query(
            r#"
            INSERT INTO users (id, username, display_name, email, role, password_hash, password_salt, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&config.demo_username)
        .bind("Pengelola Aquarium")
        .bind("admin@aquasense.local")
        .bind("owner")
        .bind(pwd_hash)
        .bind(salt)
        .bind(&now_str)
        .execute(pool)
        .await?;
    }

    // 2. Seed primary IoT device
    let existing_device: Option<(String,)> = sqlx::query_as("SELECT id FROM devices WHERE id = ?1")
        .bind(DEFAULT_DEVICE_ID)
        .fetch_optional(pool)
        .await?;

    if existing_device.is_none() {
        sqlx::query(
            r#"
            INSERT INTO devices (
                id, name, device_type, mode, connection_status, mqtt_status,
                firmware_version, last_seen, has_turbidity_sensor, has_do_sensor,
                has_leak_sensor, has_feeder_actuator, has_drain_pump, has_fill_pump,
                mqtt_verified, created_at, updated_at, sim_device_enabled
            )
            VALUES (?1, ?2, ?3, ?4, 'online', 'standby_simulation', 'v2.4.1-sim', ?5, 1, 1, 1, 1, 1, 1, 0, ?5, ?5, ?6)
            "#,
        )
        .bind(DEFAULT_DEVICE_ID)
        .bind("AquaSense Hub Pro")
        .bind("ESP32-S3 Smart Aquarium Controller")
        .bind(config.initial_mode.as_str())
        .bind(&now_str)
        .bind(if config.mqtt.device_sim_enabled { 1 } else { 0 })
        .execute(pool)
        .await?;
    }

    // 3. Seed system settings (singleton row id = 1)
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO system_settings (
            id, aquarium_name, aquarium_description, fish_count, timezone, date_format,
            temp_min, temp_max, ph_min, ph_max, water_level_min, water_level_max,
            default_feeding_portion, default_feeding_grams, max_feedings_per_day,
            feeding_cooldown_secs, water_target_level, water_change_percent,
            water_safety_min, water_safety_max, water_max_duration_secs,
            auto_feeding_enabled, auto_water_change_enabled, theme, reduce_motion, updated_at
        )
        VALUES (
            1, 'AquaSense Reef Studio', 'Akuarium Aquascape Tropis 120L — Ruang Utama', 12,
            'Asia/Jakarta', 'DD/MM/YYYY HH:mm',
            25.0, 29.0, 6.5, 7.8, 70.0, 95.0,
            'sedang', 3.5, 6, 30,
            88.0, 25.0, 45.0, 95.0, 180,
            1, 1, 'dark', 0, ?1
        )
        "#,
    )
    .bind(&now_str)
    .execute(pool)
    .await?;

    // 4. Seed historical sensor readings (last 7 days + dense last 24h) if empty
    let (sensor_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM sensor_readings")
        .fetch_one(pool)
        .await?;

    if sensor_count == 0 {
        let mut tx = pool.begin().await?;
        // 7 days hourly points (168 points) + last hour every 3 minutes (20 points)
        for hours_ago in (1..=168).rev() {
            let ts = now - Duration::hours(hours_ago);
            let phase = (hours_ago as f64) * 0.28;
            let temp = (27.2 + (phase.sin() * 0.45) + ((phase * 0.37).cos() * 0.15) * 10.0 / 10.0)
                .clamp(25.5, 28.8);
            let ph = (7.15 + ((phase * 0.5).cos() * 0.12)).clamp(6.8, 7.5);
            let water_level = (87.5 - ((168 - hours_ago) as f64 * 0.012) + (phase.sin() * 0.25))
                .clamp(82.0, 90.0);
            let turbidity = (11.2 + ((phase * 0.4).sin() * 1.4)).clamp(8.0, 16.0);
            let dissolved_o2 = (7.45 + ((phase * 0.3).cos() * 0.22)).clamp(6.8, 8.2);

            sqlx::query(
                r#"
                INSERT INTO sensor_readings (
                    device_id, temperature, ph, water_level, turbidity, dissolved_oxygen,
                    leak_detected, sensor_error, is_simulated, recorded_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, 1, ?7)
                "#,
            )
            .bind(DEFAULT_DEVICE_ID)
            .bind((temp * 100.0).round() / 100.0)
            .bind((ph * 100.0).round() / 100.0)
            .bind((water_level * 10.0).round() / 10.0)
            .bind((turbidity * 10.0).round() / 10.0)
            .bind((dissolved_o2 * 100.0).round() / 100.0)
            .bind(ts.to_rfc3339())
            .execute(&mut *tx)
            .await?;
        }

        for mins_ago in (1..=20).rev() {
            let ts = now - Duration::minutes(mins_ago * 3);
            let phase = (mins_ago as f64) * 0.35;
            let temp = 27.3 + phase.sin() * 0.18;
            let ph = 7.18 + phase.cos() * 0.05;
            let water_level = 86.4 + (phase * 0.5).sin() * 0.15;
            let turbidity = 11.4 + phase.cos() * 0.5;
            let dissolved_o2 = 7.5 + phase.sin() * 0.1;

            sqlx::query(
                r#"
                INSERT INTO sensor_readings (
                    device_id, temperature, ph, water_level, turbidity, dissolved_oxygen,
                    leak_detected, sensor_error, is_simulated, recorded_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, 0, 1, ?7)
                "#,
            )
            .bind(DEFAULT_DEVICE_ID)
            .bind((temp * 100.0).round() / 100.0)
            .bind((ph * 100.0).round() / 100.0)
            .bind((water_level * 10.0).round() / 10.0)
            .bind((turbidity * 10.0).round() / 10.0)
            .bind((dissolved_o2 * 100.0).round() / 100.0)
            .bind(ts.to_rfc3339())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
    }

    // 5. Seed default feeding schedules if empty
    let (feed_sched_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM feeding_schedules")
        .fetch_one(pool)
        .await?;

    if feed_sched_count == 0 {
        let schedules = [
            (
                "Pakan Pagi",
                "07:00",
                "Sen,Sel,Rab,Kam,Jum,Sab,Min",
                "sedang",
                3.5,
            ),
            (
                "Pakan Siang",
                "12:00",
                "Sen,Sel,Rab,Kam,Jum,Sab,Min",
                "kecil",
                2.0,
            ),
            (
                "Pakan Sore",
                "17:00",
                "Sen,Sel,Rab,Kam,Jum,Sab,Min",
                "sedang",
                3.5,
            ),
        ];
        for (label, time_hhmm, days, portion_size, grams) in schedules {
            sqlx::query(
                r#"
                INSERT INTO feeding_schedules (
                    id, device_id, label, time_hhmm, days_csv, portion_size, portion_grams,
                    enabled, created_at, updated_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8, ?8)
                "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(DEFAULT_DEVICE_ID)
            .bind(label)
            .bind(time_hhmm)
            .bind(days)
            .bind(portion_size)
            .bind(grams)
            .bind(&now_str)
            .execute(pool)
            .await?;
        }
    }

    // 6. Seed default water change schedules if empty
    let (wc_sched_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM water_change_schedules")
        .fetch_one(pool)
        .await?;

    if wc_sched_count == 0 {
        let schedules = [
            ("Pergantian Air Tengah Pekan", "09:00", "Rab", 20.0, 88.0),
            ("Pergantian Air Mingguan", "08:30", "Min", 25.0, 88.0),
        ];
        for (label, time_hhmm, days, pct, target) in schedules {
            sqlx::query(
                r#"
                INSERT INTO water_change_schedules (
                    id, device_id, label, time_hhmm, days_csv, target_change_percent,
                    target_level_percent, enabled, created_at, updated_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8, ?8)
                "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(DEFAULT_DEVICE_ID)
            .bind(label)
            .bind(time_hhmm)
            .bind(days)
            .bind(pct)
            .bind(target)
            .bind(&now_str)
            .execute(pool)
            .await?;
        }
    }

    // 7. Seed demo feeding logs, water change logs, notifications, and activity logs if empty
    let (feed_log_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM feeding_logs")
        .fetch_one(pool)
        .await?;

    if feed_log_count == 0 {
        let seed_feeds = [
            (now - Duration::hours(5), "sedang", 3.5, "Automatic"),
            (now - Duration::hours(11), "kecil", 2.0, "Automatic"),
            (now - Duration::hours(18), "sedang", 3.5, "Manual"),
        ];
        for (ts, size, grams, src) in seed_feeds {
            sqlx::query(
                r#"
                INSERT INTO feeding_logs (
                    id, command_id, device_id, portion_size, portion_grams,
                    status, source, is_simulated, executed_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, 'success', ?6, 1, ?7)
                "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(Uuid::new_v4().to_string())
            .bind(DEFAULT_DEVICE_ID)
            .bind(size)
            .bind(grams)
            .bind(src)
            .bind(ts.to_rfc3339())
            .execute(pool)
            .await?;
        }
    }

    let (wc_log_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM water_change_logs")
        .fetch_one(pool)
        .await?;

    if wc_log_count == 0 {
        let start = now - Duration::days(3);
        let end = start + Duration::seconds(42);
        sqlx::query(
            r#"
            INSERT INTO water_change_logs (
                id, command_id, device_id, state, source, is_simulated,
                initial_level, final_level, target_level, target_change_percent,
                duration_secs, started_at, completed_at
            )
            VALUES (?1, ?2, ?3, 'COMPLETED', 'Automatic', 1, 86.0, 88.0, 88.0, 25.0, 42, ?4, ?5)
            "#,
        )
        .bind(Uuid::new_v4().to_string())
        .bind(Uuid::new_v4().to_string())
        .bind(DEFAULT_DEVICE_ID)
        .bind(start.to_rfc3339())
        .bind(end.to_rfc3339())
        .execute(pool)
        .await?;
    }

    let (notif_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM notifications")
        .fetch_one(pool)
        .await?;

    if notif_count == 0 {
        let items = [
            (
                "info",
                "system",
                "Mode Simulasi Aktif",
                "AquaSense berjalan dalam Simulation Mode. Seluruh data sensor dan aktuator diberi label SIMULASI.",
                false,
                now - Duration::minutes(12),
            ),
            (
                "info",
                "feeding",
                "Pemberian Pakan Otomatis Berhasil",
                "Porsi sedang (3.5 g) telah diberikan sesuai jadwal (SIMULASI).",
                false,
                now - Duration::hours(5),
            ),
            (
                "info",
                "water_change",
                "Pergantian Air Selesai",
                "Pergantian air 25% selesai dengan level akhir 88.0% (SIMULASI).",
                true,
                now - Duration::days(3),
            ),
        ];
        for (sev, cat, title, msg, read, ts) in items {
            sqlx::query(
                r#"
                INSERT INTO notifications (id, device_id, severity, category, title, message, is_read, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(DEFAULT_DEVICE_ID)
            .bind(sev)
            .bind(cat)
            .bind(title)
            .bind(msg)
            .bind(if read { 1 } else { 0 })
            .bind(ts.to_rfc3339())
            .execute(pool)
            .await?;
        }
    }

    let (act_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM activity_logs")
        .fetch_one(pool)
        .await?;

    if act_count == 0 {
        let items = [
            (
                "system",
                "success",
                "Inisialisasi Sistem AquaSense",
                "Engine simulasi dan database SQLite berhasil diinisialisasi.",
                now - Duration::minutes(15),
            ),
            (
                "feeding",
                "success",
                "Pakan Otomatis — Pakan Pagi",
                "Feeder mengeksekusi porsi sedang (3.5 g) pada mode simulasi.",
                now - Duration::hours(5),
            ),
            (
                "water_change",
                "success",
                "Pergantian Air Terjadwal Selesai",
                "Level air dipulihkan dari 86.0% menuju target 88.0% (durasi 42 detik).",
                now - Duration::days(3),
            ),
        ];
        for (cat, status, title, details, ts) in items {
            sqlx::query(
                r#"
                INSERT INTO activity_logs (id, device_id, category, status, title, details, is_simulated, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)
                "#,
            )
            .bind(Uuid::new_v4().to_string())
            .bind(DEFAULT_DEVICE_ID)
            .bind(cat)
            .bind(status)
            .bind(title)
            .bind(details)
            .bind(ts.to_rfc3339())
            .execute(pool)
            .await?;
        }
    }

    // 8. Seed default editable aquascape objects (preserving our natural freshwater ADA composition)
    let (aq_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM aquascape_objects")
        .fetch_one(pool)
        .await?;

    if aq_count == 0 {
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

        for (idx, (id, obj_type, cat, x, y, scale, rot, layer, flip)) in
            defaults.into_iter().enumerate()
        {
            sqlx::query(
                r#"
                INSERT INTO aquascape_objects (
                    id, device_id, object_type, category, pos_x, pos_y,
                    scale, rotation, layer, flip_x, sort_order, updated_at
                )
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                "#,
            )
            .bind(id)
            .bind(DEFAULT_DEVICE_ID)
            .bind(obj_type)
            .bind(cat)
            .bind(x)
            .bind(y)
            .bind(scale)
            .bind(rot)
            .bind(layer)
            .bind(flip)
            .bind(idx as i64)
            .bind(&now_str)
            .execute(pool)
            .await?;
        }
    }

    Ok(())
}
