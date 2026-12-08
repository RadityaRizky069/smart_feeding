import 'enums.dart';
import 'json.dart';

/// `WaterChangeSchedule` — jadwal ganti air otomatis.
class WaterChangeSchedule {
  const WaterChangeSchedule({
    required this.id,
    required this.deviceId,
    required this.label,
    required this.timeHhmm,
    required this.days,
    required this.targetChangePercent,
    required this.targetLevelPercent,
    required this.enabled,
    this.lastTriggeredAt,
  });

  final String id;
  final String deviceId;
  final String label;
  final String timeHhmm;
  final List<String> days;
  final double targetChangePercent;
  final double targetLevelPercent;
  final bool enabled;
  final DateTime? lastTriggeredAt;

  factory WaterChangeSchedule.fromJson(Map<String, dynamic> j) =>
      WaterChangeSchedule(
        id: str0(j['id']),
        deviceId: str0(j['device_id']),
        label: str0(j['label']),
        timeHhmm: str0(j['time_hhmm']),
        days: (j['days'] as List?)?.whereType<String>().toList() ?? const [],
        targetChangePercent: dbl0(j['target_change_percent']),
        targetLevelPercent: dbl0(j['target_level_percent']),
        enabled: bool0(j['enabled']),
        lastTriggeredAt: dt(j['last_triggered_at']),
      );
}

/// `WaterChangeLog` — riwayat proses ganti air.
class WaterChangeLog {
  const WaterChangeLog({
    required this.id,
    required this.commandId,
    required this.deviceId,
    required this.state,
    required this.source,
    required this.isSimulated,
    required this.initialLevel,
    required this.targetLevel,
    required this.targetChangePercent,
    required this.startedAt,
    this.finalLevel,
    this.durationSecs,
    this.failureReason,
    this.completedAt,
  });

  final String id;
  final String commandId;
  final String deviceId;
  final WaterChangeState state;
  final String source;
  final bool isSimulated;
  final double initialLevel;
  final double? finalLevel;
  final double targetLevel;
  final double targetChangePercent;
  final int? durationSecs;
  final String? failureReason;
  final DateTime startedAt;
  final DateTime? completedAt;

  factory WaterChangeLog.fromJson(Map<String, dynamic> j) => WaterChangeLog(
    id: str0(j['id']),
    commandId: str0(j['command_id']),
    deviceId: str0(j['device_id']),
    state: WaterChangeState.fromWire(str0(j['state'])),
    source: str0(j['source']),
    isSimulated: bool0(j['is_simulated']),
    initialLevel: dbl0(j['initial_level']),
    finalLevel: dbl(j['final_level']),
    targetLevel: dbl0(j['target_level']),
    targetChangePercent: dbl0(j['target_change_percent']),
    durationSecs: intOrNull(j['duration_secs']),
    failureReason: strOrNull(j['failure_reason']),
    startedAt: dt(j['started_at']) ?? DateTime.now(),
    completedAt: dt(j['completed_at']),
  );
}

/// `WaterChangeLiveStatus` — GET /api/water-change/status.
class WaterChangeLiveStatus {
  const WaterChangeLiveStatus({
    required this.autoEnabled,
    required this.state,
    required this.progressPercent,
    required this.currentWaterLevel,
    required this.targetWaterLevel,
    required this.targetChangePercent,
    required this.safetyMinLevel,
    required this.safetyMaxLevel,
    required this.drainPumpActive,
    required this.fillPumpActive,
    required this.isSimulated,
    required this.statusMessage,
    this.activeCommandId,
    this.lastWaterChange,
    this.nextSchedule,
    this.recentLogs = const [],
  });

  final bool autoEnabled;
  final WaterChangeState state;
  final double progressPercent;
  final double currentWaterLevel;
  final double targetWaterLevel;
  final double targetChangePercent;
  final double safetyMinLevel;
  final double safetyMaxLevel;
  final bool drainPumpActive;
  final bool fillPumpActive;
  final bool isSimulated;
  final String? activeCommandId;
  final String statusMessage;
  final WaterChangeLog? lastWaterChange;
  final WaterChangeSchedule? nextSchedule;
  final List<WaterChangeLog> recentLogs;

  factory WaterChangeLiveStatus.fromJson(Map<String, dynamic> j) =>
      WaterChangeLiveStatus(
        autoEnabled: bool0(j['auto_enabled']),
        state: WaterChangeState.fromWire(str0(j['state'])),
        progressPercent: dbl0(j['progress_percent']),
        currentWaterLevel: dbl0(j['current_water_level']),
        targetWaterLevel: dbl0(j['target_water_level']),
        targetChangePercent: dbl0(j['target_change_percent']),
        safetyMinLevel: dbl0(j['safety_min_level']),
        safetyMaxLevel: dbl0(j['safety_max_level']),
        drainPumpActive: bool0(j['drain_pump_active']),
        fillPumpActive: bool0(j['fill_pump_active']),
        isSimulated: bool0(j['is_simulated']),
        activeCommandId: strOrNull(j['active_command_id']),
        statusMessage: str0(j['status_message']),
        lastWaterChange: j['last_water_change'] is Map
            ? WaterChangeLog.fromJson(
                (j['last_water_change'] as Map).cast<String, dynamic>(),
              )
            : null,
        nextSchedule: j['next_schedule'] is Map
            ? WaterChangeSchedule.fromJson(
                (j['next_schedule'] as Map).cast<String, dynamic>(),
              )
            : null,
        recentLogs: mapList(j['recent_logs'])
            .map(WaterChangeLog.fromJson)
            .toList(),
      );

  /// Merge event WS `water_change_status` ke snapshot terakhir.
  WaterChangeLiveStatus mergeWs({
    required WaterChangeState state,
    required double progressPercent,
    required double currentWaterLevel,
    required double targetWaterLevel,
    required bool drainPumpActive,
    required bool fillPumpActive,
    required bool isSimulated,
    required String message,
  }) => WaterChangeLiveStatus(
    autoEnabled: autoEnabled,
    state: state,
    progressPercent: progressPercent,
    currentWaterLevel: currentWaterLevel,
    targetWaterLevel: targetWaterLevel,
    targetChangePercent: targetChangePercent,
    safetyMinLevel: safetyMinLevel,
    safetyMaxLevel: safetyMaxLevel,
    drainPumpActive: drainPumpActive,
    fillPumpActive: fillPumpActive,
    isSimulated: isSimulated,
    activeCommandId: activeCommandId,
    statusMessage: message,
    lastWaterChange: lastWaterChange,
    nextSchedule: nextSchedule,
    recentLogs: recentLogs,
  );
}
