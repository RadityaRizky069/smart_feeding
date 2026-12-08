import 'json.dart';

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
  });

  final int id;
  final String deviceId;
  final double temperature;
  final double ph;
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
    ph: dbl0(j['ph']),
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
