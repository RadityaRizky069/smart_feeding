import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/aquasense_api.dart';
import '../../models/dashboard.dart';
import '../realtime/realtime_providers.dart';
import '../realtime/realtime_service.dart';

/// Snapshot dashboard — sekaligus memuat layout Aquascape Studio saat pertama kali.
final dashboardProvider = FutureProvider<DashboardResponse>((ref) async {
  ref.watch(dashboardRefreshTickProvider);
  final api = ref.read(aquasenseApiProvider);
  final dash = await api.dashboard();
  ref.read(realtimeProvider).applyDashboard(dash);

  if (!ref.read(aquascapeLoadedProvider)) {
    try {
      final layout = await api.aquascape();
      ref.read(aquascapeObjectsProvider.notifier).state = layout.objects;
      ref.read(aquascapeLoadedProvider.notifier).state = true;
    } catch (_) {
      // Tetap gunakan layout default jika endpoint aquascape belum merespons.
    }
  }
  return dash;
});
