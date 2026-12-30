/// Enum dari `shared/src/models.rs` — nilai wire mengikuti serialisasi serde.
enum DeviceMode {
  simulation,
  hardware,
  thingspeak;

  static DeviceMode fromWire(String s) => switch (s.toLowerCase()) {
    'hardware' => DeviceMode.hardware,
    'thingspeak' => DeviceMode.thingspeak,
    _ => DeviceMode.simulation,
  };

  String get label => switch (this) {
    DeviceMode.simulation => 'Simulasi',
    DeviceMode.hardware => 'MQTT Hardware',
    DeviceMode.thingspeak => 'ThingSpeak',
  };

  String get wire => name;
}

/// State machine pergantian air (SCREAMING_SNAKE_CASE di JSON).
enum WaterChangeState {
  idle,
  preCheck,
  draining,
  filling,
  verifying,
  completed,
  failed,
  stopped;

  static WaterChangeState fromWire(String s) => switch (s) {
    'PRE_CHECK' => WaterChangeState.preCheck,
    'DRAINING' => WaterChangeState.draining,
    'FILLING' => WaterChangeState.filling,
    'VERIFYING' => WaterChangeState.verifying,
    'COMPLETED' => WaterChangeState.completed,
    'FAILED' => WaterChangeState.failed,
    'STOPPED' => WaterChangeState.stopped,
    _ => WaterChangeState.idle,
  };

  String get wire => switch (this) {
    WaterChangeState.idle => 'IDLE',
    WaterChangeState.preCheck => 'PRE_CHECK',
    WaterChangeState.draining => 'DRAINING',
    WaterChangeState.filling => 'FILLING',
    WaterChangeState.verifying => 'VERIFYING',
    WaterChangeState.completed => 'COMPLETED',
    WaterChangeState.failed => 'FAILED',
    WaterChangeState.stopped => 'STOPPED',
  };

  bool get isActive => switch (this) {
    WaterChangeState.preCheck ||
    WaterChangeState.draining ||
    WaterChangeState.filling ||
    WaterChangeState.verifying => true,
    _ => false,
  };

  /// Label Indonesia — sama dengan `label_id()` di Rust.
  String get label => switch (this) {
    WaterChangeState.idle => 'Siaga (IDLE)',
    WaterChangeState.preCheck => 'Pemeriksaan Awal',
    WaterChangeState.draining => 'Menguras Air',
    WaterChangeState.filling => 'Mengisi Air Baru',
    WaterChangeState.verifying => 'Verifikasi Level',
    WaterChangeState.completed => 'Selesai',
    WaterChangeState.failed => 'Gagal',
    WaterChangeState.stopped => 'Dihentikan',
  };
}

/// State mesin feeder (SCREAMING_SNAKE_CASE di JSON).
enum FeedingRunState {
  idle,
  feeding,
  completed,
  failed;

  static FeedingRunState fromWire(String s) => switch (s) {
    'FEEDING' => FeedingRunState.feeding,
    'COMPLETED' => FeedingRunState.completed,
    'FAILED' => FeedingRunState.failed,
    _ => FeedingRunState.idle,
  };

  String get wire => name.toUpperCase();

  bool get isActive => this == FeedingRunState.feeding;
}
