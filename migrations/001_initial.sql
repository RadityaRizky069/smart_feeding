-- 001_initial.sql: Users, sessions, devices, and system settings

CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY NOT NULL,
    username TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL,
    email TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'owner',
    password_hash TEXT NOT NULL,
    password_salt TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sessions (
    token TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);

CREATE TABLE IF NOT EXISTS devices (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    device_type TEXT NOT NULL,
    mode TEXT NOT NULL DEFAULT 'simulation',
    connection_status TEXT NOT NULL DEFAULT 'online',
    mqtt_status TEXT NOT NULL DEFAULT 'disconnected',
    firmware_version TEXT,
    last_seen TEXT NOT NULL,
    has_turbidity_sensor INTEGER NOT NULL DEFAULT 1,
    has_do_sensor INTEGER NOT NULL DEFAULT 1,
    has_leak_sensor INTEGER NOT NULL DEFAULT 1,
    has_feeder_actuator INTEGER NOT NULL DEFAULT 1,
    has_drain_pump INTEGER NOT NULL DEFAULT 1,
    has_fill_pump INTEGER NOT NULL DEFAULT 1,
    mqtt_verified INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS system_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    aquarium_name TEXT NOT NULL DEFAULT 'AquaSense Reef Studio',
    aquarium_description TEXT NOT NULL DEFAULT 'Akuarium Aquascape Tropis 120L Ruang Tamu',
    fish_count INTEGER NOT NULL DEFAULT 12,
    timezone TEXT NOT NULL DEFAULT 'Asia/Jakarta',
    date_format TEXT NOT NULL DEFAULT 'DD/MM/YYYY HH:mm',
    temp_min REAL NOT NULL DEFAULT 25.0,
    temp_max REAL NOT NULL DEFAULT 29.0,
    ph_min REAL NOT NULL DEFAULT 6.5,
    ph_max REAL NOT NULL DEFAULT 7.8,
    water_level_min REAL NOT NULL DEFAULT 70.0,
    water_level_max REAL NOT NULL DEFAULT 95.0,
    default_feeding_portion TEXT NOT NULL DEFAULT 'sedang',
    default_feeding_grams REAL NOT NULL DEFAULT 3.5,
    max_feedings_per_day INTEGER NOT NULL DEFAULT 6,
    feeding_cooldown_secs INTEGER NOT NULL DEFAULT 30,
    water_target_level REAL NOT NULL DEFAULT 88.0,
    water_change_percent REAL NOT NULL DEFAULT 25.0,
    water_safety_min REAL NOT NULL DEFAULT 45.0,
    water_safety_max REAL NOT NULL DEFAULT 95.0,
    water_max_duration_secs INTEGER NOT NULL DEFAULT 180,
    auto_feeding_enabled INTEGER NOT NULL DEFAULT 1,
    auto_water_change_enabled INTEGER NOT NULL DEFAULT 1,
    theme TEXT NOT NULL DEFAULT 'dark',
    reduce_motion INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL
);
