import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:web_socket_channel/web_socket_channel.dart';

import '../../core/config/app_config.dart';
import '../../core/network/aquasense_api.dart';
import '../../models/dashboard.dart';
import '../../models/enums.dart';
import '../../models/sensor.dart';
import '../../models/ws_event.dart';
import '../notifications/notifications_page.dart';
import 'realtime_providers.dart';

/// Klien realtime AquaSense — meniru `start_realtime_client()`
/// di frontend/src/ws.rs:
/// - reconnect loop dengan backoff 1,5s → ×2 → maks 8s (reset saat tersambung)
/// - penanda stale: cek tiap 3 detik, usang setelah 60s untuk ThingSpeak, 15s lainnya tanpa `sensor_update`
/// - setiap event diterapkan ke provider state + memunculkan toast
class RealtimeService {
  RealtimeService(this._ref);

  final Ref _ref;

  bool _disposed = false;
  bool _started = false;
  bool _active = false;
  int _generation = 0;
  int _backoffMs = 1500;
  DateTime? _lastSensorRx;
  Timer? _staleTimer;
  Timer? _fallbackTimer;
  bool _fetchingLatest = false;
  WebSocketChannel? _channel;
  Completer<void>? _wake;

  void start() {
    if (_started || _disposed) return;
    _started = true;
    _active = true;
    _backoffMs = 1500;
    final runId = ++_generation;
    _connectLoop(runId);
    _fallbackTimer = Timer.periodic(
      const Duration(seconds: 10),
      (_) => _recoverSensor(runId),
    );
    _staleTimer = Timer.periodic(
      const Duration(seconds: 3),
      (_) => _checkStale(),
    );
  }

  /// Putuskan koneksi dan hentikan loop reconnect (dipanggil saat logout).
  /// [start] boleh dipanggil lagi setelah login berikutnya.
  void stop() {
    if (_disposed) return;
    _started = false;
    _active = false;
    _generation++;
    _fallbackTimer?.cancel();
    _staleTimer?.cancel();
    _staleTimer = null;
    _wakeUp();
    _closeChannel();
    _ref.read(wsConnectedProvider.notifier).state = false;
    _ref.read(dataStaleProvider.notifier).state = true;
  }

  void dispose() {
    _disposed = true;
    _fallbackTimer?.cancel();
    _staleTimer?.cancel();
    _staleTimer = null;
    _wakeUp();
    _closeChannel();
  }

  /// Putuskan koneksi sekarang agar percobaan berikutnya memakai base URL
  /// baru — dipanggil saat [baseUrlProvider] berubah (lihat realtimeProvider).
  void forceReconnect() {
    if (_disposed) return;
    _lastSensorRx = null;
    _set(latestSensorProvider, null);
    _set(recentSensorsProvider, const <SensorReading>[]);
    if (!_active) return;
    _backoffMs = 1500;
    _wakeUp(); // lewati sisa jeda backoff
    _closeChannel();
  }

  void _wakeUp() {
    final wake = _wake;
    if (wake != null && !wake.isCompleted) {
      wake.complete();
    }
  }

  void _closeChannel() {
    final ch = _channel;
    _channel = null;
    if (ch == null) return;
    try {
      ch.sink.close();
    } catch (_) {
      // sudah tertutup
    }
  }

  Future<void> _recoverSensor(int runId) async {
    if (!_isActiveRun(runId) || _fetchingLatest) return;
    final last = _lastSensorRx;
    if (_ref.read(wsConnectedProvider) && last != null &&
        DateTime.now().difference(last).inSeconds < 25) return;
    _fetchingLatest = true;
    final api = _ref.read(aquasenseApiProvider);
    try {
      final reading = await api.latestSensor();
      if (_isActiveRun(runId) && reading != null &&
          identical(api, _ref.read(aquasenseApiProvider))) {
        _handleEvent(SensorUpdateEvent(reading));
      }
    } catch (_) {
      // Keep the last real reading visible until the backend is reachable.
    } finally {
      _fetchingLatest = false;
    }
  }

  bool _recordSensor(SensorReading reading) {
    final current = _ref.read(latestSensorProvider);
    final at = reading.recordedAt;
    if (at == null || current?.id == reading.id) return false;
    final previous = current?.recordedAt;
    if (previous != null && (at.isBefore(previous) ||
        (at.isAtSameMomentAs(previous) && reading.id <= current!.id))) {
      return false;
    }
    _lastSensorRx = at;
    final rows = [..._ref.read(recentSensorsProvider), reading];
    if (rows.length > 48) rows.removeAt(0);
    _set(recentSensorsProvider, rows);
    _set(latestSensorProvider, reading);
    return true;
  }

  /// Terapkan snapshot GET /api/dashboard sebagai nilai awal state.
  void applyDashboard(DashboardResponse dash) {
    if (_disposed) return;
    if (dash.latestSensor != null) _recordSensor(dash.latestSensor!);
    _set(deviceProvider, dash.device);
    _set(settingsProvider, dash.settings);
    _set(feedingProvider, dash.feeding);
    _set(waterChangeProvider, dash.waterChange);
    _ref.read(unreadCountProvider.notifier).state = dash.unreadNotifications;
    _ref.read(themeModeProvider.notifier).state = dash.settings.theme == 'light'
        ? ThemeMode.light
        : ThemeMode.dark;
    _ref.read(reduceMotionProvider.notifier).state = dash.settings.reduceMotion;
    _checkStale();
  }

  // ── Koneksi ────────────────────────────────────────────

  bool _isActiveRun(int runId) =>
      !_disposed && _active && runId == _generation;

  Future<void> _connectLoop(int runId) async {
    while (_isActiveRun(runId)) {
      WebSocketChannel? channel;
      try {
        final url = AppConfig.wsUrl(_ref.read(baseUrlProvider));
        channel = WebSocketChannel.connect(Uri.parse(url));
        _channel = channel;
        await channel.ready;
        if (!_isActiveRun(runId)) break;

        _ref.read(wsConnectedProvider.notifier).state = true;
        _backoffMs = 1500;

        await for (final raw in channel.stream) {
          if (!_isActiveRun(runId)) break;
          if (raw is! String) continue;
          final event = WsEvent.tryParse(raw);
          if (event != null) _handleEvent(event);
        }

        // Stream selesai (server menutup).
        if (_isActiveRun(runId)) {
          _ref.read(wsConnectedProvider.notifier).state = false;
          _ref.read(dataStaleProvider.notifier).state = true;
        }
      } catch (_) {
        if (_isActiveRun(runId)) {
          _ref.read(wsConnectedProvider.notifier).state = false;
          _ref.read(dataStaleProvider.notifier).state = true;
        }
      } finally {
        if (identical(_channel, channel)) _channel = null;
        try {
          await channel?.sink.close();
        } catch (_) {
          // sudah tertutup
        }
      }

      if (!_isActiveRun(runId)) break;
      await _backoffDelay(_backoffMs);
      if (!_isActiveRun(runId)) break;
      _backoffMs = (_backoffMs * 2).clamp(1500, 8000);
    }
  }

  /// Jeda backoff yang bisa dipersingkat [forceReconnect].
  Future<void> _backoffDelay(int ms) async {
    final wake = Completer<void>();
    _wake = wake;
    try {
      await Future.any([
        Future<void>.delayed(Duration(milliseconds: ms)),
        wake.future,
      ]);
    } finally {
      if (identical(_wake, wake)) _wake = null;
    }
  }

  void _checkStale() {
    if (_disposed || !_active) return;
    final last = _lastSensorRx;
    final cloud = _ref.read(deviceProvider)?.mode == DeviceMode.thingspeak;
    final stale =
        last == null ||
        DateTime.now().difference(last) > Duration(seconds: cloud ? 60 : 15);
    _ref.read(dataStaleProvider.notifier).state = stale;
  }

  // ── Penanganan event ───────────────────────────────────

  void _handleEvent(WsEvent event) {
    switch (event) {
      case SensorUpdateEvent(:final reading):
        if (!_recordSensor(reading)) return;
        _checkStale();

        // Level air ikut diperbarui (sama dengan ws.rs).
        final wc = _ref.read(waterChangeProvider);
        if (wc != null) {
          _ref.read(waterChangeProvider.notifier).state = wc.mergeWs(
            state: wc.state,
            progressPercent: wc.progressPercent,
            currentWaterLevel: reading.waterLevel,
            targetWaterLevel: wc.targetWaterLevel,
            drainPumpActive: wc.drainPumpActive,
            fillPumpActive: wc.fillPumpActive,
            isSimulated: wc.isSimulated,
            message: wc.statusMessage,
          );
        }

      case DeviceStatusEvent(:final device):
        final previous = _ref.read(deviceProvider)?.mode;
        _ref.read(deviceProvider.notifier).state = device;
        if (previous != null && previous != device.mode) {
          _lastSensorRx = null;
          _ref.read(latestSensorProvider.notifier).state = null;
          _ref.read(dataStaleProvider.notifier).state = true;
          _ref.read(dashboardRefreshTickProvider.notifier).state++;
        }

      case FeedingStatusEvent(
        :final runState,
        :final isSimulated,
        :final message,
        :final todayCount,
        :final lastFeeding,
      ):
        final feeding = _ref.read(feedingProvider);
        if (feeding != null) {
          _ref.read(feedingProvider.notifier).state = feeding.mergeWs(
            runState: runState,
            isSimulated: isSimulated,
            todayCount: todayCount,
            lastFeeding: lastFeeding,
          );
        }
        if (runState == FeedingRunState.completed ||
            runState == FeedingRunState.failed) {
          _toast(
            runState == FeedingRunState.completed
                ? ToastKind.success
                : ToastKind.danger,
            'Status Feeder',
            message,
          );
          // Ambil ulang snapshot agar cooldown & riwayat pakan langsung akurat.
          _ref.read(dashboardRefreshTickProvider.notifier).state++;
        }

      case WaterChangeStatusEvent(
        :final state,
        :final progressPercent,
        :final currentWaterLevel,
        :final targetWaterLevel,
        :final drainPumpActive,
        :final fillPumpActive,
        :final isSimulated,
        :final message,
      ):
        final wc = _ref.read(waterChangeProvider);
        if (wc != null) {
          _ref.read(waterChangeProvider.notifier).state = wc.mergeWs(
            state: state,
            progressPercent: progressPercent,
            currentWaterLevel: currentWaterLevel,
            targetWaterLevel: targetWaterLevel,
            drainPumpActive: drainPumpActive,
            fillPumpActive: fillPumpActive,
            isSimulated: isSimulated,
            message: message,
          );
        }
        if (state == WaterChangeState.completed ||
            state == WaterChangeState.failed ||
            state == WaterChangeState.stopped) {
          _toast(
            switch (state) {
              WaterChangeState.completed => ToastKind.success,
              WaterChangeState.stopped => ToastKind.warning,
              _ => ToastKind.danger,
            },
            'Pergantian Air',
            message,
          );
          // Ambil ulang snapshot dashboard (seperti refresh_dashboard()).
          _ref.read(dashboardRefreshTickProvider.notifier).state++;
        }

      case NotificationEvent(:final item):
        _ref.read(unreadCountProvider.notifier).state =
            _ref.read(unreadCountProvider) + 1;
        // Daftar notifikasi di halaman Notifikasi ikut diperbarui real-time.
        _ref.invalidate(notificationsProvider);
        _toast(
          switch (item.severity) {
            'critical' => ToastKind.danger,
            'warning' => ToastKind.warning,
            _ => ToastKind.info,
          },
          item.title,
          item.message,
        );

      case SystemAlertEvent(:final severity, :final title, :final message):
        _toast(
          severity == 'critical' ? ToastKind.danger : ToastKind.warning,
          title,
          message,
        );
    }
  }

  void _toast(ToastKind kind, String title, String body) {
    if (_disposed) return;
    _ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  void _set<T>(StateProvider<T> provider, T value) {
    _ref.read(provider.notifier).state = value;
  }
}

final realtimeProvider = Provider<RealtimeService>((ref) {
  final service = RealtimeService(ref);
  // Base URL berubah (Pengaturan) → sambung ulang ke server baru.
  ref.listen(baseUrlProvider, (prev, next) {
    if (prev != next) service.forceReconnect();
  });
  ref.onDispose(service.dispose);
  return service;
});
