-- 003_automation.sql: Feeding, water change, notifications, and unified activity logs

CREATE TABLE IF NOT EXISTS feeding_schedules (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    label TEXT NOT NULL,
    time_hhmm TEXT NOT NULL,
    days_csv TEXT NOT NULL DEFAULT 'Sen,Sel,Rab,Kam,Jum,Sab,Min',
    portion_size TEXT NOT NULL DEFAULT 'sedang',
    portion_grams REAL NOT NULL DEFAULT 3.5,
    enabled INTEGER NOT NULL DEFAULT 1,
    last_triggered_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS feeding_logs (
    id TEXT PRIMARY KEY NOT NULL,
    command_id TEXT NOT NULL UNIQUE,
    device_id TEXT NOT NULL,
    portion_size TEXT NOT NULL,
    portion_grams REAL NOT NULL,
    status TEXT NOT NULL,
    source TEXT NOT NULL,
    is_simulated INTEGER NOT NULL DEFAULT 1,
    error_message TEXT,
    executed_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_feeding_logs_executed_at
    ON feeding_logs(executed_at DESC);

CREATE TABLE IF NOT EXISTS water_change_schedules (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    label TEXT NOT NULL,
    time_hhmm TEXT NOT NULL,
    days_csv TEXT NOT NULL DEFAULT 'Rab,Min',
    target_change_percent REAL NOT NULL DEFAULT 25.0,
    target_level_percent REAL NOT NULL DEFAULT 88.0,
    enabled INTEGER NOT NULL DEFAULT 1,
    last_triggered_at TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS water_change_logs (
    id TEXT PRIMARY KEY NOT NULL,
    command_id TEXT NOT NULL UNIQUE,
    device_id TEXT NOT NULL,
    state TEXT NOT NULL,
    source TEXT NOT NULL,
    is_simulated INTEGER NOT NULL DEFAULT 1,
    initial_level REAL NOT NULL,
    final_level REAL,
    target_level REAL NOT NULL,
    target_change_percent REAL NOT NULL,
    duration_secs INTEGER,
    failure_reason TEXT,
    started_at TEXT NOT NULL,
    completed_at TEXT,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_water_change_logs_started_at
    ON water_change_logs(started_at DESC);

CREATE TABLE IF NOT EXISTS notifications (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    category TEXT NOT NULL,
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    is_read INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_notifications_created_at
    ON notifications(created_at DESC);

CREATE TABLE IF NOT EXISTS activity_logs (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    category TEXT NOT NULL,
    status TEXT NOT NULL,
    title TEXT NOT NULL,
    details TEXT NOT NULL,
    is_simulated INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_activity_logs_created_at
    ON activity_logs(created_at DESC);
