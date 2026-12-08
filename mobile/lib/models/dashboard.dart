import 'device.dart';
import 'feeding.dart';
import 'json.dart';
import 'notification.dart';
import 'sensor.dart';
import 'settings.dart';
import 'water_change.dart';

/// `DashboardResponse` — GET /api/dashboard (snapshot awal sebelum WS).
class DashboardResponse {
  const DashboardResponse({
    required this.device,
    required this.settings,
    required this.feeding,
    required this.waterChange,
    required this.unreadNotifications,
    required this.recentNotifications,
    required this.serverTime,
    this.latestSensor,
  });

  final DeviceInfo device;
  final SystemSettings settings;
  final SensorReading? latestSensor;
  final FeedingStatusResponse feeding;
  final WaterChangeLiveStatus waterChange;
  final int unreadNotifications;
  final List<NotificationItem> recentNotifications;
  final DateTime? serverTime;

  factory DashboardResponse.fromJson(Map<String, dynamic> j) =>
      DashboardResponse(
        device: DeviceInfo.fromJson(
          (j['device'] as Map?)?.cast<String, dynamic>() ?? const {},
        ),
        settings: SystemSettings.fromJson(
          (j['settings'] as Map?)?.cast<String, dynamic>() ?? const {},
        ),
        latestSensor: j['latest_sensor'] is Map
            ? SensorReading.fromJson(
                (j['latest_sensor'] as Map).cast<String, dynamic>(),
              )
            : null,
        feeding: FeedingStatusResponse.fromJson(
          (j['feeding'] as Map?)?.cast<String, dynamic>() ?? const {},
        ),
        waterChange: WaterChangeLiveStatus.fromJson(
          (j['water_change'] as Map?)?.cast<String, dynamic>() ?? const {},
        ),
        unreadNotifications: int0(j['unread_notifications']),
        recentNotifications: mapList(j['recent_notifications'])
            .map(NotificationItem.fromJson)
            .toList(),
        serverTime: dt(j['server_time']),
      );
}

/// `CommandResponse` — hasil aksi aktuator (feeding/water-change).
class CommandResponse {
  const CommandResponse({
    required this.ok,
    required this.commandId,
    required this.message,
    required this.isSimulated,
  });

  final bool ok;
  final String commandId;
  final String message;
  final bool isSimulated;

  factory CommandResponse.fromJson(Map<String, dynamic> j) => CommandResponse(
    ok: bool0(j['ok']),
    commandId: str0(j['command_id']),
    message: str0(j['message']),
    isSimulated: bool0(j['is_simulated']),
  );
}

/// `HealthResponse` — GET /api/health.
class HealthResponse {
  const HealthResponse({
    required this.status,
    required this.version,
    required this.mode,
    required this.database,
    required this.serverTime,
  });

  final String status;
  final String version;
  final String mode;
  final String database;
  final DateTime? serverTime;

  factory HealthResponse.fromJson(Map<String, dynamic> j) => HealthResponse(
    status: str0(j['status']),
    version: str0(j['version']),
    mode: str0(j['mode']),
    database: str0(j['database']),
    serverTime: dt(j['server_time']),
  );
}
