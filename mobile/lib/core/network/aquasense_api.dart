import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../models/analytics.dart';
import '../../models/aquascape.dart';
import '../../models/auth.dart';
import '../../models/dashboard.dart';
import '../../models/device.dart';
import '../../models/feeding.dart';
import '../../models/notification.dart';
import '../../models/sensor.dart';
import '../../models/settings.dart';
import '../../models/water_change.dart';
import 'api_client.dart';

/// Permukaan endpoint REST — port dari fungsi-fungsi di
/// frontend/src/api.rs. Hanya [ApiClient] yang menyentuh jaringan.
class AquasenseApi {
  AquasenseApi(this._c);

  final ApiClient _c;

  // ── Auth ───────────────────────────────────────────────

  Future<AuthStatus> authStatus() async =>
      AuthStatus.fromJson(await _c.get('/api/auth/status'));

  Future<LoginResponse> login(String username, String password) async =>
      LoginResponse.fromJson(
        await _c.post(
          '/api/auth/login',
          body: {'username': username, 'password': password},
        ),
      );

  Future<LoginResponse> demoLogin() async =>
      LoginResponse.fromJson(await _c.post('/api/auth/demo'));

  Future<void> logout() => _c.post('/api/auth/logout');

  // ── Dashboard & sensor ─────────────────────────────────

  Future<DashboardResponse> dashboard() async =>
      DashboardResponse.fromJson(await _c.get('/api/dashboard'));

  Future<SensorReading?> latestSensor() async {
    final data = await _c.get('/api/sensors/latest');
    return data.isEmpty ? null : SensorReading.fromJson(data);
  }

  Future<SensorHistoryResponse> sensorHistory(String period) async {
    try {
      return SensorHistoryResponse.fromJson(
        await _c.get('/api/sensors/history', query: {'period': period}),
      );
    } on ApiFailure catch (e) {
      if (period != '10m' || e.statusCode != 400) rethrow;
      final hourly = await sensorHistory('1h');
      return SensorHistoryResponse(
        period: period,
        isSimulated: hourly.isSimulated,
        readings: hourly.readings,
      );
    }
  }

  Future<SensorSummaryResponse> sensorSummary(String period) async =>
      SensorSummaryResponse.fromJson(
        await _c.get('/api/sensors/summary', query: {'period': period}),
      );

  Future<HealthResponse> health() async =>
      HealthResponse.fromJson(await _c.get('/api/health'));

  // ── Perangkat ──────────────────────────────────────────

  Future<DevicesResponse> devices() async =>
      DevicesResponse.fromJson(await _c.get('/api/devices'));

  Future<AquascapeLayoutResponse> aquascape() async =>
      AquascapeLayoutResponse.fromJson(await _c.get('/api/aquascape'));

  Future<AquascapeLayoutResponse> saveAquascape(
    List<AquascapeObject> objects,
  ) async => AquascapeLayoutResponse.fromJson(
    await _c.put(
      '/api/aquascape',
      body: {'objects': objects.map((o) => o.toJson()).toList()},
    ),
  );

  // ── Pemberian pakan ────────────────────────────────────

  Future<FeedingStatusResponse> feedingStatus() async =>
      FeedingStatusResponse.fromJson(await _c.get('/api/feeding/status'));

  Future<List<FeedingSchedule>> feedingSchedules() async {
    final list = await _c.getList('/api/feeding/schedules');
    return list.map(FeedingSchedule.fromJson).toList();
  }

  Future<CommandResponse> manualFeed({
    required String commandId,
    required String portionSize,
    required double portionGrams,
  }) async => CommandResponse.fromJson(
    await _c.post(
      '/api/feeding/manual',
      body: {
        'command_id': commandId,
        'portion_size': portionSize,
        'portion_grams': portionGrams,
      },
    ),
  );

  Future<FeedingStatusResponse> toggleFeedingAuto(bool enabled) async =>
      FeedingStatusResponse.fromJson(
        await _c.post('/api/feeding/toggle', body: {'enabled': enabled}),
      );

  Future<void> createFeedingSchedule({
    required String label,
    required String timeHhmm,
    required List<String> days,
    required String portionSize,
    required double portionGrams,
    bool enabled = true,
  }) => _c.post(
    '/api/feeding/schedules',
    body: _feedingScheduleBody(
      label: label,
      timeHhmm: timeHhmm,
      days: days,
      portionSize: portionSize,
      portionGrams: portionGrams,
      enabled: enabled,
    ),
  );

  Future<void> updateFeedingSchedule(
    String id, {
    required String label,
    required String timeHhmm,
    required List<String> days,
    required String portionSize,
    required double portionGrams,
    bool enabled = true,
  }) => _c.put(
    '/api/feeding/schedules/$id',
    body: _feedingScheduleBody(
      label: label,
      timeHhmm: timeHhmm,
      days: days,
      portionSize: portionSize,
      portionGrams: portionGrams,
      enabled: enabled,
    ),
  );

  Future<void> deleteFeedingSchedule(String id) =>
      _c.delete('/api/feeding/schedules/$id');

  Map<String, dynamic> _feedingScheduleBody({
    required String label,
    required String timeHhmm,
    required List<String> days,
    required String portionSize,
    required double portionGrams,
    required bool enabled,
  }) => {
    'label': label,
    'time_hhmm': timeHhmm,
    'days': days,
    'portion_size': portionSize,
    'portion_grams': portionGrams,
    'enabled': enabled,
  };

  // ── Pergantian air ─────────────────────────────────────

  Future<WaterChangeLiveStatus> waterChangeStatus() async =>
      WaterChangeLiveStatus.fromJson(await _c.get('/api/water-change/status'));

  Future<List<WaterChangeSchedule>> waterChangeSchedules() async {
    final list = await _c.getList('/api/water-change/schedules');
    return list.map(WaterChangeSchedule.fromJson).toList();
  }

  Future<CommandResponse> startWaterChange({
    required String commandId,
    double? targetChangePercent,
    double? targetLevel,
  }) async => CommandResponse.fromJson(
    await _c.post(
      '/api/water-change/start',
      body: {
        'command_id': commandId,
        'target_change_percent': targetChangePercent,
        'target_level': targetLevel,
      },
    ),
  );

  Future<CommandResponse> stopWaterChange({String? reason}) async =>
      CommandResponse.fromJson(
        await _c.post('/api/water-change/stop', body: {'reason': reason}),
      );

  Future<WaterChangeLiveStatus> toggleWaterChangeAuto(bool enabled) async =>
      WaterChangeLiveStatus.fromJson(
        await _c.post('/api/water-change/toggle', body: {'enabled': enabled}),
      );

  Future<void> createWaterChangeSchedule({
    required String label,
    required String timeHhmm,
    required List<String> days,
    required double targetChangePercent,
    required double targetLevelPercent,
    bool enabled = true,
  }) => _c.post(
    '/api/water-change/schedules',
    body: _waterScheduleBody(
      label: label,
      timeHhmm: timeHhmm,
      days: days,
      targetChangePercent: targetChangePercent,
      targetLevelPercent: targetLevelPercent,
      enabled: enabled,
    ),
  );

  Future<void> updateWaterChangeSchedule(
    String id, {
    required String label,
    required String timeHhmm,
    required List<String> days,
    required double targetChangePercent,
    required double targetLevelPercent,
    bool enabled = true,
  }) => _c.put(
    '/api/water-change/schedules/$id',
    body: _waterScheduleBody(
      label: label,
      timeHhmm: timeHhmm,
      days: days,
      targetChangePercent: targetChangePercent,
      targetLevelPercent: targetLevelPercent,
      enabled: enabled,
    ),
  );

  Future<void> deleteWaterChangeSchedule(String id) =>
      _c.delete('/api/water-change/schedules/$id');

  Map<String, dynamic> _waterScheduleBody({
    required String label,
    required String timeHhmm,
    required List<String> days,
    required double targetChangePercent,
    required double targetLevelPercent,
    required bool enabled,
  }) => {
    'label': label,
    'time_hhmm': timeHhmm,
    'days': days,
    'target_change_percent': targetChangePercent,
    'target_level_percent': targetLevelPercent,
    'enabled': enabled,
  };

  // ── Log, notifikasi, pengaturan ────────────────────────

  Future<List<ActivityLogItem>> logs({
    String category = 'all',
    String status = 'all',
    String date = '',
  }) async {
    final list = await _c.getList(
      '/api/logs',
      query: {
        if (category.isNotEmpty && category != 'all') 'category': category,
        if (status.isNotEmpty && status != 'all') 'status': status,
        if (date.isNotEmpty) 'date': date,
      },
    );
    return list.map(ActivityLogItem.fromJson).toList();
  }

  Future<NotificationsResponse> notifications() async =>
      NotificationsResponse.fromJson(await _c.get('/api/notifications'));

  Future<void> markNotificationRead(String id) =>
      _c.put('/api/notifications/$id/read');

  Future<void> markAllNotificationsRead() =>
      _c.put('/api/notifications/read-all');

  Future<SystemSettings> settings() async =>
      SystemSettings.fromJson(await _c.get('/api/settings'));

  Future<SystemSettings> updateSettings(SystemSettings settings) async =>
      SystemSettings.fromJson(
        await _c.put('/api/settings', body: settings.toUpdateJson()),
      );
}

final aquasenseApiProvider = Provider<AquasenseApi>(
  (ref) => AquasenseApi(ref.watch(apiClientProvider)),
);
