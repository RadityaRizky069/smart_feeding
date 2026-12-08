import 'enums.dart';
import 'json.dart';

/// `FeedingSchedule` — jadwal pakan otomatis.
class FeedingSchedule {
  const FeedingSchedule({
    required this.id,
    required this.deviceId,
    required this.label,
    required this.timeHhmm,
    required this.days,
    required this.portionSize,
    required this.portionGrams,
    required this.enabled,
    this.lastTriggeredAt,
  });

  final String id;
  final String deviceId;
  final String label;
  final String timeHhmm;
  final List<String> days;
  final String portionSize;
  final double portionGrams;
  final bool enabled;
  final DateTime? lastTriggeredAt;

  factory FeedingSchedule.fromJson(Map<String, dynamic> j) => FeedingSchedule(
    id: str0(j['id']),
    deviceId: str0(j['device_id']),
    label: str0(j['label']),
    timeHhmm: str0(j['time_hhmm']),
    days: (j['days'] as List?)?.whereType<String>().toList() ?? const [],
    portionSize: str0(j['portion_size']),
    portionGrams: dbl0(j['portion_grams']),
    enabled: bool0(j['enabled']),
    lastTriggeredAt: dt(j['last_triggered_at']),
  );
}

/// `FeedingLog` — riwayat eksekusi pakan.
class FeedingLog {
  const FeedingLog({
    required this.id,
    required this.commandId,
    required this.deviceId,
    required this.portionSize,
    required this.portionGrams,
    required this.status,
    required this.source,
    required this.isSimulated,
    required this.executedAt,
    this.errorMessage,
  });

  final String id;
  final String commandId;
  final String deviceId;
  final String portionSize;
  final double portionGrams;
  final String status;
  final String source;
  final bool isSimulated;
  final String? errorMessage;
  final DateTime? executedAt;

  factory FeedingLog.fromJson(Map<String, dynamic> j) => FeedingLog(
    id: str0(j['id']),
    commandId: str0(j['command_id']),
    deviceId: str0(j['device_id']),
    portionSize: str0(j['portion_size']),
    portionGrams: dbl0(j['portion_grams']),
    status: str0(j['status']),
    source: str0(j['source']),
    isSimulated: bool0(j['is_simulated']),
    errorMessage: strOrNull(j['error_message']),
    executedAt: dt(j['executed_at']),
  );
}

/// `FeedingStatusResponse` — GET /api/feeding/status.
class FeedingStatusResponse {
  const FeedingStatusResponse({
    required this.autoEnabled,
    required this.runState,
    required this.feederDeviceStatus,
    required this.isSimulated,
    required this.todayCount,
    required this.maxPerDay,
    required this.cooldownRemainingSecs,
    required this.recentLogs,
    this.lastFeeding,
    this.nextSchedule,
  });

  final bool autoEnabled;
  final FeedingRunState runState;
  final String feederDeviceStatus;
  final bool isSimulated;
  final int todayCount;
  final int maxPerDay;
  final int cooldownRemainingSecs;
  final FeedingLog? lastFeeding;
  final FeedingSchedule? nextSchedule;
  final List<FeedingLog> recentLogs;

  factory FeedingStatusResponse.fromJson(Map<String, dynamic> j) =>
      FeedingStatusResponse(
        autoEnabled: bool0(j['auto_enabled']),
        runState: FeedingRunState.fromWire(str0(j['run_state'])),
        feederDeviceStatus: str0(j['feeder_device_status']),
        isSimulated: bool0(j['is_simulated']),
        todayCount: int0(j['today_count']),
        maxPerDay: int0(j['max_per_day']),
        cooldownRemainingSecs: int0(j['cooldown_remaining_secs']),
        lastFeeding: j['last_feeding'] is Map
            ? FeedingLog.fromJson(
                (j['last_feeding'] as Map).cast<String, dynamic>(),
              )
            : null,
        nextSchedule: j['next_schedule'] is Map
            ? FeedingSchedule.fromJson(
                (j['next_schedule'] as Map).cast<String, dynamic>(),
              )
            : null,
        recentLogs: mapList(j['recent_logs']).map(FeedingLog.fromJson).toList(),
      );

  /// Merge event WS `feeding_status` ke snapshot terakhir — perilaku
  /// sama dengan `store.feeding.update(...)` di frontend/src/ws.rs.
  FeedingStatusResponse mergeWs({
    required FeedingRunState runState,
    required bool isSimulated,
    required int todayCount,
    FeedingLog? lastFeeding,
  }) {
    final logs = List<FeedingLog>.from(recentLogs);
    if (lastFeeding != null) {
      logs.insert(0, lastFeeding);
      if (logs.length > 20) logs.removeRange(20, logs.length);
    }
    return FeedingStatusResponse(
      autoEnabled: autoEnabled,
      runState: runState,
      feederDeviceStatus: feederDeviceStatus,
      isSimulated: isSimulated,
      todayCount: todayCount,
      maxPerDay: maxPerDay,
      cooldownRemainingSecs: cooldownRemainingSecs,
      lastFeeding: lastFeeding ?? this.lastFeeding,
      nextSchedule: nextSchedule,
      recentLogs: logs,
    );
  }
}
