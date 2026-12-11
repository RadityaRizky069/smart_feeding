import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/notification.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import 'logs_provider.dart';

const _kLogCategories = <String, String>{
  'all': 'Semua',
  'feeding': 'Feeding',
  'water_change': 'Water Change',
  'sensor_alert': 'Sensor Alert',
  'device_status': 'Device Status',
  'system': 'System',
};

const _kLogStatuses = <String, String>{
  'all': 'Semua Status',
  'success': 'Success',
  'failed': 'Failed',
  'warning': 'Warning',
  'pending': 'Pending',
};

/// History / Activity Logs — port 1:1 dari `frontend/src/pages/activity_logs.rs`
/// dengan filter kategori & status bergaya Neutral Liquid Glass.
class HistoryPage extends ConsumerWidget {
  const HistoryPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final logs = ref.watch(logsProvider);
    final catFilter = ref.watch(logCategoryFilterProvider);
    final statusFilter = ref.watch(logStatusFilterProvider);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Activity Logs', style: theme.textTheme.headlineSmall),
              const SizedBox(height: 4),
              Text(
                'Riwayat pemberian pakan, pergantian air, peringatan sensor, dan event sistem.',
                style: theme.textTheme.bodySmall,
              ),
            ],
          ),
        ),
        const SizedBox(height: 14),

        // Filter Kategori
        SizedBox(
          height: 36,
          child: ListView(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            scrollDirection: Axis.horizontal,
            children: [
              for (final entry in _kLogCategories.entries)
                Padding(
                  padding: const EdgeInsets.only(right: 8),
                  child: _FilterGlassPill(
                    label: entry.value,
                    selected: catFilter == entry.key,
                    onTap: () =>
                        ref.read(logCategoryFilterProvider.notifier).state =
                            entry.key,
                  ),
                ),
            ],
          ),
        ),
        const SizedBox(height: 8),

        // Filter Status
        SizedBox(
          height: 32,
          child: ListView(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            scrollDirection: Axis.horizontal,
            children: [
              for (final entry in _kLogStatuses.entries)
                Padding(
                  padding: const EdgeInsets.only(right: 8),
                  child: _FilterGlassPill(
                    label: entry.value,
                    selected: statusFilter == entry.key,
                    subtle: true,
                    onTap: () =>
                        ref.read(logStatusFilterProvider.notifier).state =
                            entry.key,
                  ),
                ),
            ],
          ),
        ),
        const SizedBox(height: 10),

        Expanded(
          child: RefreshIndicator(
            onRefresh: () async => ref.invalidate(logsProvider),
            child: logs.when(
              loading: () => const Center(
                child: CircularProgressIndicator(strokeWidth: 2),
              ),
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
                        variant: GlassVariant.sheer,
                        child: Text(
                          'Belum ada aktivitas yang cocok dengan filter ini.',
                          style: theme.textTheme.bodySmall,
                        ),
                      ),
                    ],
                  );
                }
                return ListView.separated(
                  padding: const EdgeInsets.fromLTRB(16, 4, 16, 108),
                  itemCount: items.length,
                  separatorBuilder: (_, _) => const SizedBox(height: 10),
                  itemBuilder: (context, i) => _LogTile(item: items[i]),
                );
              },
            ),
          ),
        ),
      ],
    );
  }
}

class _FilterGlassPill extends StatelessWidget {
  const _FilterGlassPill({
    required this.label,
    required this.selected,
    required this.onTap,
    this.subtle = false,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;
  final bool subtle;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final bg = selected
        ? (isDark ? const Color(0x2BFFFFFF) : const Color(0xEB121418))
        : (isDark
              ? (subtle ? const Color(0x08FFFFFF) : const Color(0x0EFFFFFF))
              : const Color(0x55FFFFFF));
    final border = selected
        ? (isDark ? const Color(0x47FFFFFF) : const Color(0xEB121418))
        : (isDark ? const Color(0x16FFFFFF) : const Color(0x1E121418));
    final fg = selected
        ? Colors.white
        : (isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight);

    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: AppTokens.durationIn,
        curve: AppTokens.easeFluid,
        alignment: Alignment.center,
        padding: EdgeInsets.symmetric(horizontal: subtle ? 11 : 14),
        decoration: BoxDecoration(
          color: bg,
          borderRadius: BorderRadius.circular(AppTokens.radiusPill),
          border: Border.all(color: border),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: subtle ? 11.8 : 12.6,
            fontWeight: FontWeight.w500,
            color: fg,
          ),
        ),
      ),
    );
  }
}

class _LogTile extends StatelessWidget {
  const _LogTile({required this.item});

  final ActivityLogItem item;

  StatusTone get _tone => switch (item.status.toLowerCase()) {
    'success' => StatusTone.success,
    'failed' => StatusTone.danger,
    'warning' => StatusTone.warning,
    _ => StatusTone.neutral,
  };

  IconData get _icon => switch (item.category) {
    'feeding' => Icons.set_meal_outlined,
    'water_change' => Icons.waves_outlined,
    'sensor_alert' => Icons.sensors_outlined,
    'device_status' => Icons.memory_outlined,
    _ => Icons.info_outline,
  };

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final toneColor = statusColor(context, _tone);

    return GlassCard(
      variant: GlassVariant.frosted,
      padding: const EdgeInsets.all(15),
      radius: 20,
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 34,
            height: 34,
            decoration: BoxDecoration(
              color: isDark
                  ? const Color(0x0DFFFFFF)
                  : const Color(0x66FFFFFF),
              borderRadius: BorderRadius.circular(11),
              border: Border.all(color: toneColor.withValues(alpha: 0.28)),
            ),
            child: Icon(_icon, size: 17, color: toneColor),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        item.title,
                        style: theme.textTheme.titleSmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    const SizedBox(width: 8),
                    StatusBadge(
                      label: item.status.toUpperCase(),
                      tone: _tone,
                      dot: true,
                    ),
                  ],
                ),
                const SizedBox(height: 5),
                Text(item.details, style: theme.textTheme.bodySmall),
                const SizedBox(height: 6),
                Row(
                  children: [
                    Text(
                      fmtDateTime(item.createdAt),
                      style: theme.textTheme.labelSmall,
                    ),
                    if (item.isSimulated) ...[
                      const SizedBox(width: 8),
                      const StatusBadge(
                        label: 'SIMULASI',
                        tone: StatusTone.neutral,
                        dot: false,
                      ),
                    ],
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
