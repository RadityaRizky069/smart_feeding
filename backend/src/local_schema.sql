CREATE TABLE IF NOT EXISTS sensor_readings (
    channel_id INTEGER NOT NULL,
    thingspeak_entry_id INTEGER NOT NULL,
    device_id TEXT NOT NULL,
    recorded_at TEXT NOT NULL,
    temperature REAL NOT NULL,
    tds REAL,
    turbidity REAL,
    water_level REAL NOT NULL,
    soil_moisture REAL,
    weight REAL,
    servo_angle REAL,
    PRIMARY KEY (channel_id, thingspeak_entry_id)
);

CREATE INDEX IF NOT EXISTS sensor_readings_by_time
    ON sensor_readings(channel_id, recorded_at, thingspeak_entry_id);

CREATE TABLE IF NOT EXISTS sync_state (
    channel_id INTEGER PRIMARY KEY,
    synced_until TEXT NOT NULL
);

-- Batas paling awal yang riwayatnya sudah pernah diambil dari ThingSpeak (backfill terpisah dari cursor sinkronisasi).
CREATE TABLE IF NOT EXISTS backfill_state (
    channel_id INTEGER PRIMARY KEY,
    covered_from TEXT NOT NULL
);

CREATE VIEW IF NOT EXISTS sensor_readings_wib AS
    SELECT *, datetime(recorded_at, '+7 hours') AS waktu_wib FROM sensor_readings;
