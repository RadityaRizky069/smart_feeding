import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../models/device.dart';
import '../../models/feeding.dart';
import '../../models/sensor.dart';
import '../../models/water_change.dart';

/// Status koneksi WebSocket (setara `store.ws_connected`).
final wsConnectedProvider = StateProvider<bool>((_) => false);

/// Data dianggap usang jika >15 detik tanpa sensor update
/// (setara `store.data_stale`).
final dataStaleProvider = StateProvider<bool>((_) => true);

/// Pembacaan sensor terbaru (REST snapshot + event `sensor_update`).
final latestSensorProvider = StateProvider<SensorReading?>((_) => null);

/// Info perangkat (REST snapshot + event `device_status`).
final deviceProvider = StateProvider<DeviceInfo?>((_) => null);

/// Status pemberian pakan (REST snapshot + event `feeding_status`).
final feedingProvider = StateProvider<FeedingStatusResponse?>((_) => null);

/// Status pergantian air (REST snapshot + event `water_change_status`).
final waterChangeProvider = StateProvider<WaterChangeLiveStatus?>((_) => null);

/// Jumlah notifikasi belum dibaca.
final unreadCountProvider = StateProvider<int>((_) => 0);

/// Tick penanda agar dashboard diambil ulang dari server
/// (dipakai saat event WS menandai proses selesai — seperti
/// `store.refresh_dashboard()` di ws.rs).
final dashboardRefreshTickProvider = StateProvider<int>((_) => 0);

/// Jenis toast — setara `store.push_toast(kind, title, body)`.
enum ToastKind { success, danger, warning, info }

class AppToast {
  const AppToast({required this.kind, required this.title, required this.body});

  final ToastKind kind;
  final String title;
  final String body;
}

/// Toast terbaru menunggu ditampilkan (UI mengosongkan setelah tampil).
final toastProvider = StateProvider<AppToast?>((_) => null);
