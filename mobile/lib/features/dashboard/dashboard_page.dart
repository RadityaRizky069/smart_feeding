import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../models/enums.dart';
import '../../models/feeding.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../notifications/notifications_page.dart';
import '../realtime/realtime_providers.dart';
import 'dashboard_provider.dart';

/// Beranda — menampilkan snapshot dashboard + data live dari WebSocket.
class DashboardPage extends ConsumerWidget {
  const DashboardPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    final dash = ref.watch(dashboardProvider);

    // Data live (di-seed dari snapshot, diperbarui event WS).
    final sensor = ref.watch(latestSensorProvider);
    final device = ref.watch(deviceProvider);
    final feeding = ref.watch(feedingProvider);
    final waterChange = ref.watch(waterChangeProvider);
    final connected = ref.watch(wsConnectedProvider);
    final stale = ref.watch(dataStaleProvider);
    final unread = ref.watch(unreadCountProvider);

    if (dash.isLoading && dash.valueOrNull == null) {
      return const Center(child: CircularProgressIndicator());
    }

    final snapshot = dash.valueOrNull;
    final settings = snapshot?.settings;
    final error = dash.error;

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        // ── Judul + status koneksi ──
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text('Beranda', style: theme.textTheme.headlineSmall),
            Row(
              children: [
                IconButton(
                  onPressed: () => Navigator.of(context).push(
                    MaterialPageRoute<void>(
                      builder: (_) => const NotificationsPage(),
                    ),
                  ),
                  icon: Badge(
                    isLabelVisible: unread > 0,
                    label: Text('$unread'),
                    child: const Icon(Icons.notifications_outlined),
                  ),
                ),
                const SizedBox(width: 4),
                if (!connected)
                  const StatusBadge(label: 'OFFLINE', tone: StatusTone.danger)
                else if (stale)
                  const StatusBadge(
                    label: 'DATA USANG',
                    tone: StatusTone.warning,
                  )
                else
                  const StatusBadge(label: 'LANGSUNG', tone: StatusTone.info),
              ],
            ),
          ],
        ),
        const SizedBox(height: 16),

        if (error != null)
          GlassCard(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  'Gagal memuat dashboard',
                  style: theme.textTheme.titleMedium,
                ),
                const SizedBox(height: 6),
                Text('$error', style: theme.textTheme.bodySmall),
              ],
            ),
          )
        else ...[
          // ── Kartu kolam ──
          GlassCard(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        settings?.aquariumName.isNotEmpty == true
                            ? settings!.aquariumName
                            : 'Kolam Utama',
                        style: theme.textTheme.titleLarge,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    if (device != null)
                      StatusBadge(
                        label: device.mode == DeviceMode.simulation
                            ? 'SIMULASI'
                            : 'HARDWARE',
                        tone: StatusTone.info,
                      ),
                  ],
                ),
                const SizedBox(height: 6),
                Text(
                  [
                    if (settings != null && settings.fishCount > 0)
                      '${settings.fishCount} ikan',
                    if (device != null) device.name,
                    if (device != null)
                      device.isOnline ? 'tersambung' : 'terputus',
                  ].join(' • '),
                  style: theme.textTheme.bodySmall,
                ),
              ],
            ),
          ),
          const SizedBox(height: 12),

          // ── Metrik sensor ──
          GridView(
            shrinkWrap: true,
            physics: const NeverScrollableScrollPhysics(),
            gridDelegate: const SliverGridDelegateWithFixedCrossAxisCount(
              crossAxisCount: 2,
              mainAxisSpacing: 12,
              crossAxisSpacing: 12,
              childAspectRatio: 1.55,
            ),
            children: [
              _MetricCard(
                label: 'Suhu',
                value: sensor == null
                    ? '--'
                    : sensor.temperature.toStringAsFixed(1),
                unit: '°C',
                tone: _tone(
                  sensor?.temperature,
                  settings?.tempMin,
                  settings?.tempMax,
                  ref,
                ),
              ),
              _MetricCard(
                label: 'pH',
                value: sensor == null ? '--' : sensor.ph.toStringAsFixed(2),
                unit: '',
                tone: _tone(sensor?.ph, settings?.phMin, settings?.phMax, ref),
              ),
              _MetricCard(
                label: 'Level Air',
                value: sensor == null
                    ? '--'
                    : sensor.waterLevel.toStringAsFixed(0),
                unit: '%',
                tone: _tone(
                  sensor?.waterLevel,
                  settings?.waterLevelMin,
                  settings?.waterLevelMax,
                  ref,
                ),
              ),
              _MetricCard(
                label: 'Kekeruhan',
                value: sensor?.turbidity?.toStringAsFixed(1) ?? '--',
                unit: 'NTU',
                tone: sensor?.leakDetected == true
                    ? StatusTone.danger
                    : StatusTone.neutral,
              ),
            ],
          ),
          const SizedBox(height: 12),

          // ── Ringkasan pakan & air ──
          Row(
            children: [
              Expanded(
                child: GlassCard(
                  padding: const EdgeInsets.all(16),
                  child: _SummaryTile(
                    title: 'Pakan',
                    value: feeding == null
                        ? '--'
                        : '${feeding.todayCount}/${feeding.maxPerDay}',
                    subtitle: _feedingSubtitle(feeding),
                    tone: switch (feeding?.runState) {
                      FeedingRunState.feeding => StatusTone.info,
                      FeedingRunState.failed => StatusTone.danger,
                      FeedingRunState.completed => StatusTone.success,
                      _ => StatusTone.neutral,
                    },
                    theme: theme,
                  ),
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: GlassCard(
                  padding: const EdgeInsets.all(16),
                  child: _SummaryTile(
                    title: 'Ganti Air',
                    value: waterChange == null
                        ? '--'
                        : '${waterChange.progressPercent.toStringAsFixed(0)}%',
                    subtitle: waterChange?.state.label ?? '—',
                    tone: switch (waterChange?.state) {
                      null => StatusTone.neutral,
                      _ when waterChange!.state.isActive => StatusTone.info,
                      _ => StatusTone.neutral,
                    },
                    theme: theme,
                  ),
                ),
              ),
            ],
          ),
        ],
      ],
    );
  }

  static String? _feedingSubtitle(FeedingStatusResponse? feeding) {
    if (feeding == null) return null;
    return switch (feeding.runState) {
      FeedingRunState.feeding => 'Sedang berjalan…',
      FeedingRunState.completed => 'Selesai',
      FeedingRunState.failed => 'Gagal',
      FeedingRunState.idle =>
        feeding.autoEnabled ? 'Otomatis aktif' : 'Otomatis nonaktif',
    };
  }

  /// Warna nilai: success dalam rentang, danger di luar rentang.
  static StatusTone _tone(
    double? value,
    double? min,
    double? max,
    WidgetRef ref,
  ) {
    if (value == null || min == null || max == null) return StatusTone.neutral;
    return (value < min || value > max)
        ? StatusTone.danger
        : StatusTone.success;
  }
}

class _MetricCard extends StatelessWidget {
  const _MetricCard({
    required this.label,
    required this.value,
    required this.unit,
    required this.tone,
  });

  final String label;
  final String value;
  final String unit;
  final StatusTone tone;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final color = statusColor(context, tone);

    return GlassCard(
      padding: const EdgeInsets.all(14),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisAlignment: MainAxisAlignment.center,
        children: [
          Text(label, style: theme.textTheme.labelMedium),
          const SizedBox(height: 4),
          Row(
            crossAxisAlignment: CrossAxisAlignment.end,
            children: [
              Text(
                value,
                style: theme.textTheme.displaySmall?.copyWith(color: color),
              ),
              if (unit.isNotEmpty) ...[
                const SizedBox(width: 3),
                Padding(
                  padding: const EdgeInsets.only(bottom: 3),
                  child: Text(
                    unit,
                    style: theme.textTheme.labelMedium?.copyWith(
                      color: theme.colorScheme.onSurfaceVariant,
                    ),
                  ),
                ),
              ],
            ],
          ),
        ],
      ),
    );
  }
}

class _SummaryTile extends StatelessWidget {
  const _SummaryTile({
    required this.title,
    required this.value,
    required this.subtitle,
    required this.tone,
    required this.theme,
  });

  final String title;
  final String value;
  final String? subtitle;
  final StatusTone tone;
  final ThemeData theme;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text(title, style: theme.textTheme.labelMedium),
            Icon(Icons.circle, size: 8, color: statusColor(context, tone)),
          ],
        ),
        const SizedBox(height: 6),
        Text(value, style: theme.textTheme.titleLarge),
        if (subtitle != null) ...[
          const SizedBox(height: 2),
          Text(subtitle!, style: theme.textTheme.bodySmall),
        ],
      ],
    );
  }
}
