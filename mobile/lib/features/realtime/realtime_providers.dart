import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../models/aquascape.dart';
import '../../models/device.dart';
import '../../models/feeding.dart';
import '../../models/sensor.dart';
import '../../models/settings.dart';
import '../../models/water_change.dart';

/// Indeks halaman aktif di shell utama:
/// 0=Overview, 1=Monitoring, 2=Feeding, 3=Water, 4=Schedules, 5=History, 6=Settings.
final shellNavIndexProvider = StateProvider<int>((_) => 0);

/// Mode tema aktif (disinkronkan dengan `SystemSettings.theme` & SessionStore).
final themeModeProvider = StateProvider<ThemeMode>((_) => ThemeMode.dark);

/// Preferensi kurangi animasi (`SystemSettings.reduce_motion`).
final reduceMotionProvider = StateProvider<bool>((_) => false);

/// Status koneksi WebSocket (setara `store.ws_connected`).
final wsConnectedProvider = StateProvider<bool>((_) => false);

/// Ambang data usang 60 detik untuk ThingSpeak dan 15 detik untuk mode lain.
final dataStaleProvider = StateProvider<bool>((_) => true);

/// Pembacaan sensor terbaru (REST snapshot + event `sensor_update`).
final latestSensorProvider = StateProvider<SensorReading?>((_) => null);
final recentSensorsProvider = StateProvider<List<SensorReading>>((_) => const []);

/// Info perangkat (REST snapshot + event `device_status`).
final deviceProvider = StateProvider<DeviceInfo?>((_) => null);

/// Pengaturan sistem terbaru (REST snapshot + PUT /api/settings).
final settingsProvider = StateProvider<SystemSettings?>((_) => null);

/// Status pemberian pakan (REST snapshot + event `feeding_status`).
final feedingProvider = StateProvider<FeedingStatusResponse?>((_) => null);

/// Status pergantian air (REST snapshot + event `water_change_status`).
final waterChangeProvider = StateProvider<WaterChangeLiveStatus?>((_) => null);

/// Tata letak objek Aquascape Studio (disinkronkan GET/PUT /api/aquascape).
final aquascapeObjectsProvider = StateProvider<List<AquascapeObject>>(
  (_) => List<AquascapeObject>.from(kDefaultAquascapeObjects),
);

/// Penanda apakah layout aquascape dari server sudah pernah dimuat.
final aquascapeLoadedProvider = StateProvider<bool>((_) => false);

/// Jumlah notifikasi belum dibaca.
final unreadCountProvider = StateProvider<int>((_) => 0);

/// Tick penanda agar dashboard diambil ulang dari server.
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
