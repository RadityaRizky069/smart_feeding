-- 004_aquascape.sql: Persistent customizable aquascape layout objects

CREATE TABLE IF NOT EXISTS aquascape_objects (
    id TEXT PRIMARY KEY NOT NULL,
    device_id TEXT NOT NULL,
    object_type TEXT NOT NULL,
    category TEXT NOT NULL,
    pos_x REAL NOT NULL,
    pos_y REAL NOT NULL,
    scale REAL NOT NULL DEFAULT 1.0,
    rotation REAL NOT NULL DEFAULT 0.0,
    layer TEXT NOT NULL DEFAULT 'midground',
    flip_x INTEGER NOT NULL DEFAULT 0,
    sort_order INTEGER NOT NULL DEFAULT 0,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (device_id) REFERENCES devices(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_aquascape_device_order
    ON aquascape_objects(device_id, sort_order ASC);
