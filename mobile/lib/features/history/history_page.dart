import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/utils/time_fmt.dart';
import '../../models/notification.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import 'logs_provider.dart';

/// Label pil filter kategori — kunci = nilai `category` di backend.
const _kLogCategories = <String, String>{
  'all': 'Semua',
  'feeding': 'Pakan',
  'water_change': 'Ganti Air',
  'sensor_alert': 'Sensor',
  'device_status': 'Perangkat',
  'system': 'Sistem',
};

/// Riwayat — log aktivitas dari GET /api/logs dengan filter kategori
/// dan tarik-muat-ulang.
class HistoryPage extends ConsumerWidget {
  const HistoryPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final logs = ref.watch(logsProvider);
    final filter = ref.watch(logCategoryFilterProvider);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: Text('Riwayat', style: theme.textTheme.headlineSmall),
        ),
        // ── Filter kategori ──
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 10, 16, 0),
          child: SizedBox(
            height: 36,
            child: ListView(
              scrollDirection: Axis.horizontal,
              children: [
                for (final entry in _kLogCategories.entries)
                  Padding(
                    padding: const EdgeInsets.only(right: 8),
                    child: ChoiceChip(
                      label: Text(entry.value),
                      selected: filter == entry.key,
                      onSelected: (_) =>
                          ref.read(logCategoryFilterProvider.notifier).state =
                              entry.key,
                      visualDensity: VisualDensity.compact,
                    ),
                  ),
              ],
            ),
          ),
        ),
        Expanded(
          child: RefreshIndicator(
            onRefresh: () async => ref.invalidate(logsProvider),
            child: logs.when(
              loading: () => const Center(child: CircularProgressIndicator()),
              error: (e, _) => ListView(
                padding: const EdgeInsets.all(16),
                children: [
                  GlassCard(
                    child: Text(
                      'Gagal memuat log: $e',
                      style: theme.textTheme.bodySmall,
                    ),
                  ),
                ],
              ),
              data: (items) {
                if (items.isEmpty) {
                  return ListView(
                    padding: const EdgeInsets.all(16),
                    children: [
                      GlassCard(
                        child: Text(
                          'Belum ada aktivitas. Aksi pakan & ganti air akan '
                          'tercatat di sini.',
                          style: theme.textTheme.bodySmall,
                        ),
                      ),
                    ],
                  );
                }
                return ListView.separated(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 96),
                  itemCount: items.length,
                  separatorBuilder: (_, _) => const SizedBox(height: 10),
                  itemBuilder: (context, i) =>
                      _LogTile(item: items[i], theme: theme),
                );
              },
            ),
          ),
        ),
      ],
    );
  }
}

class _LogTile extends StatelessWidget {
  const _LogTile({required this.item, required this.theme});

  final ActivityLogItem item;
  final ThemeData theme;

  StatusTone get _tone => switch (item.status) {
    'success' => StatusTone.success,
    'failed' => StatusTone.danger,
    'warning' => StatusTone.warning,
    _ => StatusTone.neutral,
  };

  IconData get _icon => switch (item.category) {
    'feeding' => Icons.pets_outlined,
    'water_change' => Icons.waves_outlined,
    'sensor_alert' => Icons.sensors_outlined,
    'device_status' => Icons.devices_other_outlined,
    _ => Icons.info_outline,
  };

  @override
  Widget build(BuildContext context) {
    return GlassCard(
      padding: const EdgeInsets.all(14),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(_icon, size: 20, color: statusColor(context, _tone)),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        item.title,
                        style: theme.textTheme.titleSmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    Text(
                      fmtDateTime(item.createdAt),
                      style: theme.textTheme.labelSmall,
                    ),
                  ],
                ),
                const SizedBox(height: 4),
                Text(item.details, style: theme.textTheme.bodySmall),
                if (item.isSimulated) ...[
                  const SizedBox(height: 6),
                  const StatusBadge(label: 'SIMULASI', dot: false),
                ],
              ],
            ),
          ),
        ],
      ),
    );
  }
}
