import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/aquasense_api.dart';
import '../../models/notification.dart';
import '../realtime/realtime_providers.dart';

/// Filter kategori log aktif ('all' = semua) — dipilih lewat pil di Riwayat.
final logCategoryFilterProvider = StateProvider<String>((_) => 'all');

/// Daftar log aktivitas — diambil ulang saat ada event WS yang
/// menandai proses selesai ([dashboardRefreshTickProvider])
/// atau saat filter kategori berubah.
final logsProvider = FutureProvider<List<ActivityLogItem>>((ref) {
  ref.watch(dashboardRefreshTickProvider);
  final category = ref.watch(logCategoryFilterProvider);
  return ref.read(aquasenseApiProvider).logs(category: category);
});
