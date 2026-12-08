import 'dart:convert';

import 'device.dart';
import 'enums.dart';
import 'feeding.dart';
import 'json.dart';
import 'notification.dart';
import 'sensor.dart';

/// Envelope event WebSocket — serde
/// `#[serde(tag = "type", content = "payload", rename_all = "snake_case")]`:
/// `{"type": "...", "payload": {...}}`. Lihat `WsEvent` di models.rs.
sealed class WsEvent {
  const WsEvent();

  /// Parse satu frame teks; null jika bukan event yang dikenal.
  static WsEvent? tryParse(String raw) {
    try {
      final decoded = jsonDecode(raw);
      if (decoded is! Map<String, dynamic>) return null;
      final payload = decoded['payload'];
      final p = payload is Map
          ? payload.cast<String, dynamic>()
          : const <String, dynamic>{};

      return switch (decoded['type']) {
        'sensor_update' => SensorUpdateEvent(SensorReading.fromJson(p)),
        'device_status' => DeviceStatusEvent(DeviceInfo.fromJson(p)),
        'feeding_status' => FeedingStatusEvent(
          runState: FeedingRunState.fromWire(str0(p['run_state'])),
          isSimulated: bool0(p['is_simulated']),
          message: str0(p['message']),
          todayCount: int0(p['today_count']),
          lastFeeding: p['last_feeding'] is Map
              ? FeedingLog.fromJson(
                  (p['last_feeding'] as Map).cast<String, dynamic>(),
                )
              : null,
        ),
        'water_change_status' => WaterChangeStatusEvent(
          state: WaterChangeState.fromWire(str0(p['state'])),
          progressPercent: dbl0(p['progress_percent']),
          currentWaterLevel: dbl0(p['current_water_level']),
          targetWaterLevel: dbl0(p['target_water_level']),
          drainPumpActive: bool0(p['drain_pump_active']),
          fillPumpActive: bool0(p['fill_pump_active']),
          isSimulated: bool0(p['is_simulated']),
          message: str0(p['message']),
        ),
        'notification' => NotificationEvent(NotificationItem.fromJson(p)),
        'system_alert' => SystemAlertEvent(
          severity: str0(p['severity']),
          title: str0(p['title']),
          message: str0(p['message']),
          timestamp: dt(p['timestamp']),
        ),
        _ => null,
      };
    } on FormatException {
      return null;
    } catch (_) {
      return null;
    }
  }
}

final class SensorUpdateEvent extends WsEvent {
  const SensorUpdateEvent(this.reading);
  final SensorReading reading;
}

final class DeviceStatusEvent extends WsEvent {
  const DeviceStatusEvent(this.device);
  final DeviceInfo device;
}

final class FeedingStatusEvent extends WsEvent {
  const FeedingStatusEvent({
    required this.runState,
    required this.isSimulated,
    required this.message,
    required this.todayCount,
    required this.lastFeeding,
  });

  final FeedingRunState runState;
  final bool isSimulated;
  final String message;
  final int todayCount;
  final FeedingLog? lastFeeding;
}

final class WaterChangeStatusEvent extends WsEvent {
  const WaterChangeStatusEvent({
    required this.state,
    required this.progressPercent,
    required this.currentWaterLevel,
    required this.targetWaterLevel,
    required this.drainPumpActive,
    required this.fillPumpActive,
    required this.isSimulated,
    required this.message,
  });

  final WaterChangeState state;
  final double progressPercent;
  final double currentWaterLevel;
  final double targetWaterLevel;
  final bool drainPumpActive;
  final bool fillPumpActive;
  final bool isSimulated;
  final String message;
}

final class NotificationEvent extends WsEvent {
  const NotificationEvent(this.item);
  final NotificationItem item;
}

final class SystemAlertEvent extends WsEvent {
  const SystemAlertEvent({
    required this.severity,
    required this.title,
    required this.message,
    required this.timestamp,
  });

  final String severity;
  final String title;
  final String message;
  final DateTime? timestamp;
}
