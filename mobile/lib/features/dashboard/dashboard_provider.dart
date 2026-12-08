import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/aquasense_api.dart';
import '../../models/dashboard.dart';
import '../realtime/realtime_providers.dart';
import '../realtime/realtime_service.dart';

/// Snapshot dashboard — diambil saat shell terbuka dan diambil ulang
/// ketika [dashboardRefreshTickProvider] berubah (event WS menandai
/// proses selesai). Hasilnya di-seed ke provider realtime sehingga
/// halaman cukup membaca state realtime untuk data live.
final dashboardProvider = FutureProvider<DashboardResponse>((ref) async {
  ref.watch(dashboardRefreshTickProvider);
  final dash = await ref.read(aquasenseApiProvider).dashboard();
  ref.read(realtimeProvider).applyDashboard(dash);
  return dash;
});
