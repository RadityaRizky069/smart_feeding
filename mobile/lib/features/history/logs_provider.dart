import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/aquasense_api.dart';
import '../../models/notification.dart';
import '../realtime/realtime_providers.dart';

/// Filter kategori log aktif ('all' = semua).
final logCategoryFilterProvider = StateProvider<String>((_) => 'all');

/// Filter status log aktif ('all' = semua).
final logStatusFilterProvider = StateProvider<String>((_) => 'all');

/// Daftar log aktivitas — diambil ulang saat proses selesai atau filter berubah.
final logsProvider = FutureProvider<List<ActivityLogItem>>((ref) {
  ref.watch(dashboardRefreshTickProvider);
  final category = ref.watch(logCategoryFilterProvider);
  final status = ref.watch(logStatusFilterProvider);
  return ref
      .read(aquasenseApiProvider)
      .logs(category: category, status: status);
});
