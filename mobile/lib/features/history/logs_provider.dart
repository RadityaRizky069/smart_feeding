import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/aquasense_api.dart';
import '../../models/notification.dart';
import '../realtime/realtime_providers.dart';

/// Daftar log aktivitas — diambil ulang saat ada event WS yang
/// menandai proses selesai ([dashboardRefreshTickProvider]).
final logsProvider = FutureProvider<List<ActivityLogItem>>((ref) {
  ref.watch(dashboardRefreshTickProvider);
  return ref.read(aquasenseApiProvider).logs();
});
