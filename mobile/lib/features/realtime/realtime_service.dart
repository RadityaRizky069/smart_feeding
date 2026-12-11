import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:web_socket_channel/web_socket_channel.dart';

import '../../core/config/app_config.dart';
import '../../models/dashboard.dart';
import '../../models/enums.dart';
import '../../models/ws_event.dart';
import 'realtime_providers.dart';

/// Klien realtime AquaSense — meniru `start_realtime_client()`
/// di frontend/src/ws.rs:
/// - reconnect loop dengan backoff 1,5s → ×2 → maks 8s (reset saat tersambung)
/// - penanda stale: cek tiap 3 detik, usang jika >15s tanpa `sensor_update`
/// - setiap event diterapkan ke provider state + memunculkan toast
class RealtimeService {
  RealtimeService(this._ref);

  final Ref _ref;

  bool _disposed = false;
  bool _started = false;
  int _backoffMs = 1500;
  DateTime? _lastSensorRx;
  Timer? _staleTimer;
  WebSocketChannel? _channel;
  Completer<void>? _wake;

  void start() {
    if (_started || _disposed) return;
    _started = true;
    _connectLoop();
    _staleTimer = Timer.periodic(
      const Duration(seconds: 3),
      (_) => _checkStale(),
    );
  }

  void dispose() {
    _disposed = true;
    _staleTimer?.cancel();
    _staleTimer = null;
    _wake?.complete();
  }

  /// Putuskan koneksi sekarang agar percobaan berikutnya memakai base URL
  /// baru — dipanggil saat [baseUrlProvider] berubah (lihat realtimeProvider).
  void forceReconnect() {
    if (_disposed) return;
    _backoffMs = 1500;
    _wake?.complete(); // lewati sisa jeda backoff
    final ch = _channel;
    if (ch != null) {
      try {
        ch.sink.close();
      } catch (_) {
        // sudah tertutup
      }
    }
  }

  /// Terapkan snapshot GET /api/dashboard sebagai nilai awal state.
  void applyDashboard(DashboardResponse dash) {
    if (_disposed) return;
    _set(latestSensorProvider, dash.latestSensor);
    _set(deviceProvider, dash.device);
    _set(settingsProvider, dash.settings);
    _set(feedingProvider, dash.feeding);
    _set(waterChangeProvider, dash.waterChange);
    _ref.read(unreadCountProvider.notifier).state = dash.unreadNotifications;
    _ref.read(themeModeProvider.notifier).state =
        dash.settings.theme == 'light' ? ThemeMode.light : ThemeMode.dark;
    _ref.read(reduceMotionProvider.notifier).state = dash.settings.reduceMotion;
    if (dash.latestSensor != null) {
      _lastSensorRx = DateTime.now();
      _ref.read(dataStaleProvider.notifier).state = false;
    }
  }

  // ── Koneksi ────────────────────────────────────────────

  Future<void> _connectLoop() async {
    while (!_disposed) {
      WebSocketChannel? channel;
      try {
        final url = AppConfig.wsUrl(_ref.read(baseUrlProvider));
        channel = WebSocketChannel.connect(Uri.parse(url));
        _channel = channel;
        await channel.ready;

        _ref.read(wsConnectedProvider.notifier).state = true;
        _backoffMs = 1500;

        await for (final raw in channel.stream) {
          if (_disposed) break;
          if (raw is! String) continue;
          final event = WsEvent.tryParse(raw);
          if (event != null) _handleEvent(event);
        }

        // Stream selesai (server menutup).
        _ref.read(wsConnectedProvider.notifier).state = false;
        _ref.read(dataStaleProvider.notifier).state = true;
      } catch (_) {
        if (!_disposed) {
          _ref.read(wsConnectedProvider.notifier).state = false;
          _ref.read(dataStaleProvider.notifier).state = true;
        }
      } finally {
        _channel = null;
        try {
          await channel?.sink.close();
        } catch (_) {
          // sudah tertutup
        }
      }

      if (_disposed) break;
      await _backoffDelay(_backoffMs);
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
      _wake = null;
    }
  }

  void _checkStale() {
    if (_disposed) return;
    final connected = _ref.read(wsConnectedProvider);
    final last = _lastSensorRx;
    final stale =
        !connected ||
        last == null ||
        DateTime.now().difference(last) > const Duration(seconds: 15);
    if (stale) _ref.read(dataStaleProvider.notifier).state = true;
  }

  // ── Penanganan event ───────────────────────────────────

  void _handleEvent(WsEvent event) {
    switch (event) {
      case SensorUpdateEvent(:final reading):
        _lastSensorRx = DateTime.now();
        _ref.read(dataStaleProvider.notifier).state = false;
        _ref.read(latestSensorProvider.notifier).state = reading;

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
        _ref.read(deviceProvider.notifier).state = device;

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
