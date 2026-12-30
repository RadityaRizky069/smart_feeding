import 'json.dart';

List<SensorReading> chartReadings(
  List<SensorReading> history,
  List<SensorReading> recent,
  String period,
  DateTime now,
) {
  final window = switch (period) {
    '10m' => const Duration(minutes: 10),
    '1h' => const Duration(hours: 1),
    '6h' => const Duration(hours: 6),
    '7d' => const Duration(days: 7),
    _ => const Duration(hours: 24),
  };
  final start = now.subtract(window);
  final newest = history.isEmpty ? null : history.last.recordedAt;
  final entries = <int, SensorReading>{};
  for (final r in [...history, ...recent.where((r) =>
      period == '10m' || newest == null || r.recordedAt?.isBefore(newest) == false)]) {
    final id = r.thingSpeakEntryId;
    if (id != null && r.recordedAt?.isBefore(start) == false) entries[id] = r;
  }
  final rows = entries.values.toList()..sort((a, b) {
    final order = a.recordedAt!.compareTo(b.recordedAt!);
    return order != 0 ? order : a.id.compareTo(b.id);
  });
  if (rows.length <= 48) return rows;
  return List.generate(48, (i) => rows[i * (rows.length - 1) ~/ 47]);
}

/// `SensorReading` — satu pembacaan sensor (REST & event WS).
class SensorReading {
  const SensorReading({
    required this.id,
    required this.deviceId,
    required this.temperature,
    required this.ph,
    required this.waterLevel,
    required this.leakDetected,
    required this.sensorError,
    required this.isSimulated,
    required this.recordedAt,
    this.turbidity,
    this.dissolvedOxygen,
    this.tds,
    this.soilMoisture,
    this.weight,
    this.servoAngle,
    this.thingSpeakEntryId,
  });

  final int id;
  final String deviceId;
  final double temperature;
  final double? ph;
  final double? tds;
  final double? soilMoisture;
  final double? weight;
  final double? servoAngle;
  final int? thingSpeakEntryId;
  final double waterLevel;
  final double? turbidity;
  final double? dissolvedOxygen;
  final bool leakDetected;
  final bool sensorError;
  final bool isSimulated;
  final DateTime? recordedAt;

  factory SensorReading.fromJson(Map<String, dynamic> j) => SensorReading(
    id: int0(j['id']),
    deviceId: str0(j['device_id']),
    temperature: dbl0(j['temperature']),
    ph: dbl(j['ph']),
    tds: dbl(j['tds']),
    soilMoisture: dbl(j['soil_moisture']),
    weight: dbl(j['weight']),
    servoAngle: dbl(j['servo_angle']),
    thingSpeakEntryId: intOrNull(j['thingspeak_entry_id']),
    waterLevel: dbl0(j['water_level']),
    turbidity: dbl(j['turbidity']),
    dissolvedOxygen: dbl(j['dissolved_oxygen']),
    leakDetected: bool0(j['leak_detected']),
    sensorError: bool0(j['sensor_error']),
    isSimulated: bool0(j['is_simulated']),
    recordedAt: dt(j['recorded_at']),
  );
}

/// `SensorHistoryResponse` — GET /api/sensors/history?period=…
class SensorHistoryResponse {
  const SensorHistoryResponse({
    required this.period,
    required this.isSimulated,
    required this.readings,
  });

  final String period;
  final bool isSimulated;
  final List<SensorReading> readings;

  factory SensorHistoryResponse.fromJson(Map<String, dynamic> j) =>
      SensorHistoryResponse(
        period: str0(j['period']),
        isSimulated: bool0(j['is_simulated']),
        readings: mapList(j['readings']).map(SensorReading.fromJson).toList(),
      );
}
