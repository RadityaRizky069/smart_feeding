-- 002_sensor_data.sql: Time-series sensor readings

CREATE TABLE IF NOT EXISTS sensor_readings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT NOT NULL,
    temperature REAL NOT NULL,
    ph REAL NOT NULL,
    water_level REAL NOT NULL,
    turbidity REAL,
    dissolved_oxygen REAL,
    leak_detected INTEGER NOT NULL DEFAULT 0,
    sensor_error INTEGER NOT NULL DEFAULT 0,
    is_simulated INTEGER NOT NULL DEFAULT 1,
    recorded_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_sensor_readings_device_time
    ON sensor_readings(device_id, recorded_at DESC);
