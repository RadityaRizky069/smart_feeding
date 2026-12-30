import 'package:aquasense_mobile/core/utils/time_fmt.dart';
import 'package:aquasense_mobile/models/enums.dart';
import 'package:aquasense_mobile/models/sensor.dart';
import 'package:aquasense_mobile/models/ws_event.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('Live menggabungkan riwayat dan WS tanpa duplikat atau data usang', () {
    final now = DateTime.utc(2026, 1, 1, 1, 0, 20);
    SensorReading row(int id, int age) => SensorReading.fromJson({
      'id': id,
      'thingspeak_entry_id': id,
      'temperature': 27.5,
      'recorded_at': now.subtract(Duration(seconds: age)).toIso8601String(),
    });
    final rows = chartReadings(
      [row(1, 601), row(2, 40)],
      [row(2, 40), row(4, 0), row(3, 20)],
      '10m',
      now,
    );
    expect(rows.map((r) => r.id), [2, 3, 4]);
    expect(fmtSensorTime(rows.last.recordedAt), '08:00:20 WIB');
  });

  test('ThingSpeak memakai mode dan field yang sama dengan backend', () {
    expect(DeviceMode.fromWire('thingspeak'), DeviceMode.thingspeak);
    expect(DeviceMode.thingspeak.wire, 'thingspeak');
    final event = WsEvent.tryParse(r"""{
      "type":"sensor_update",
      "payload":{"id":42,"device_id":"AQ-IOT-001","temperature":27.1,
        "tds":221,"turbidity":9.6,"water_level":83,"weight":36,
        "soil_moisture":52,"servo_angle":90,"thingspeak_entry_id":109,
        "ph":null,"dissolved_oxygen":null,"is_simulated":false,
        "recorded_at":"2024-01-02T00:10:00Z"}
    }""") as SensorUpdateEvent;
    final s = event.reading;
    expect(s.thingSpeakEntryId, 109);
    expect(s.temperature, 27.1);
    expect(s.tds, 221);
    expect(s.turbidity, 9.6);
    expect(s.waterLevel, 83);
    expect(s.soilMoisture, 52);
    expect(s.weight, 36);
    expect(s.servoAngle, 90);
    expect(s.ph, isNull);
    expect(s.dissolvedOxygen, isNull);
    expect(fmtDateTime(s.recordedAt, wib: true), '2 Jan, 07:10');
  });

  test('Data lama tanpa field ThingSpeak tetap terbaca', () {
    final sample = SensorReading.fromJson({'ph': 7.4, 'is_simulated': true});
    expect(sample.ph, 7.4);
    expect(sample.tds, isNull);
    expect(sample.thingSpeakEntryId, isNull);
  });
}
