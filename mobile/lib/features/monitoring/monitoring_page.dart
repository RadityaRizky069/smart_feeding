import 'package:fl_chart/fl_chart.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/enums.dart';
import '../../models/sensor.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../dashboard/dashboard_provider.dart';
import '../realtime/realtime_providers.dart';

final sensorHistoryPeriodProvider = StateProvider<String>((_) => '24h');

final sensorHistoryProvider = FutureProvider<SensorHistoryResponse>((ref) {
  final period = ref.watch(sensorHistoryPeriodProvider);
  ref.watch(dashboardRefreshTickProvider);
  return ref.read(aquasenseApiProvider).sensorHistory(period);
});

/// Monitoring — port 1:1 dari `frontend/src/pages/monitoring.rs`:
/// Kartu semua sensor (Suhu, pH, Level Air, Kekeruhan, DO jika tersedia,
/// Konektivitas) + grafik riwayat interaktif (`fl_chart`) untuk 1h / 6h / 24h / 7d.
class MonitoringPage extends ConsumerStatefulWidget {
  const MonitoringPage({super.key});

  @override
  ConsumerState<MonitoringPage> createState() => _MonitoringPageState();
}

class _MonitoringPageState extends ConsumerState<MonitoringPage> {
  String _metric = 'temp'; // temp | ph | water

  static const _periods = <(String, String)>[
    ('1h', '1 Jam'),
    ('6h', '6 Jam'),
    ('24h', '24 Jam'),
    ('7d', '7 Hari'),
  ];

  static const _metrics = <(String, String, String)>[
    ('temp', 'Temperature', '°C'),
    ('ph', 'pH Level', ''),
    ('water', 'Water Level', '%'),
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final sensor = ref.watch(latestSensorProvider);
    final device = ref.watch(deviceProvider);
    final settings =
        ref.watch(settingsProvider) ??
        ref.watch(dashboardProvider).valueOrNull?.settings;
    final period = ref.watch(sensorHistoryPeriodProvider);
    final historyAsync = ref.watch(sensorHistoryProvider);

    final temp = sensor?.temperature;
    final ph = sensor?.ph;
    final wl = sensor?.waterLevel;
    final turb = sensor?.turbidity;
    final doVal = sensor?.dissolvedOxygen;
    final isSim =
        sensor?.isSimulated ?? (device?.mode == DeviceMode.simulation);

    final tStatus = _rangeStatus(temp, settings?.tempMin ?? 25, settings?.tempMax ?? 29);
    final pStatus = _rangeStatus(ph, settings?.phMin ?? 6.5, settings?.phMax ?? 7.8);
    final wStatus = _rangeStatus(wl, settings?.waterLevelMin ?? 70, settings?.waterLevelMax ?? 95);

    return RefreshIndicator(
      onRefresh: () async {
        ref.invalidate(dashboardProvider);
        ref.invalidate(sensorHistoryProvider);
      },
      child: ListView(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 108),
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Monitoring', style: theme.textTheme.headlineSmall),
                    const SizedBox(height: 4),
                    Text(
                      'Pemantauan sensor real-time dan grafik riwayat kualitas air.',
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                ),
              ),
              if (isSim)
                const StatusBadge(
                  label: 'SIMULASI',
                  tone: StatusTone.neutral,
                  dot: false,
                ),
            ],
          ),
          const SizedBox(height: 18),

          if (sensor?.leakDetected == true || sensor?.sensorError == true) ...[
            GlassCard(
              variant: GlassVariant.smoke,
              padding: const EdgeInsets.all(16),
              child: Row(
                children: [
                  Icon(
                    Icons.warning_amber_rounded,
                    color: statusColor(context, StatusTone.danger),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Text(
                      sensor?.leakDetected == true
                          ? 'Indikasi kebocoran terdeteksi! Segera periksa kondisi akuarium.'
                          : 'Sensor melaporkan error pembacaan. Periksa koneksi perangkat.',
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: statusColor(context, StatusTone.danger),
                      ),
                    ),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 14),
          ],

          // Grid Kartu Sensor
          GridView.count(
            crossAxisCount: 2,
            shrinkWrap: true,
            physics: const NeverScrollableScrollPhysics(),
            mainAxisSpacing: 12,
            crossAxisSpacing: 12,
            childAspectRatio: 1.24,
            children: [
              _SensorCardTile(
                icon: Icons.thermostat_outlined,
                title: 'Temperature',
                value: temp == null ? '--' : temp.toStringAsFixed(1),
                unit: '°C',
                statusLabel: tStatus.$2,
                statusTone: tStatus.$1,
                subtitle:
                    'Rentang ${(settings?.tempMin ?? 25).toStringAsFixed(0)}–${(settings?.tempMax ?? 29).toStringAsFixed(0)} °C',
              ),
              _SensorCardTile(
                icon: Icons.science_outlined,
                title: 'pH Level',
                value: ph == null ? '--' : ph.toStringAsFixed(2),
                unit: '',
                statusLabel: pStatus.$2,
                statusTone: pStatus.$1,
                subtitle:
                    'Rentang ${(settings?.phMin ?? 6.5).toStringAsFixed(1)}–${(settings?.phMax ?? 7.8).toStringAsFixed(1)}',
              ),
              _SensorCardTile(
                icon: Icons.water_drop_outlined,
                title: 'Water Level',
                value: wl == null ? '--' : wl.toStringAsFixed(1),
                unit: '%',
                statusLabel: wStatus.$2,
                statusTone: wStatus.$1,
                subtitle:
                    'Batas ${(settings?.waterLevelMin ?? 70).toStringAsFixed(0)}–${(settings?.waterLevelMax ?? 95).toStringAsFixed(0)}%',
              ),
              _SensorCardTile(
                icon: Icons.waves_outlined,
                title: 'Turbidity',
                value: (device?.hasTurbiditySensor == false || turb == null)
                    ? '--'
                    : turb.toStringAsFixed(1),
                unit: 'NTU',
                statusLabel: turb == null
                    ? 'Tidak Ada'
                    : turb > 25
                    ? 'Keruh'
                    : 'Jernih',
                statusTone: turb == null
                    ? StatusTone.neutral
                    : turb > 25
                    ? StatusTone.warning
                    : StatusTone.success,
                subtitle: device?.hasTurbiditySensor == false
                    ? 'Sensor tidak terpasang'
                    : 'Kejernihan air',
              ),
              if (device?.hasDoSensor == true && doVal != null)
                _SensorCardTile(
                  icon: Icons.bubble_chart_outlined,
                  title: 'Dissolved O₂',
                  value: doVal.toStringAsFixed(1),
                  unit: 'mg/L',
                  statusLabel: doVal < 5.0 ? 'Rendah' : 'Baik',
                  statusTone: doVal < 5.0
                      ? StatusTone.warning
                      : StatusTone.success,
                  subtitle: 'Oksigen terlarut',
                ),
              _SensorCardTile(
                icon: Icons.wifi_rounded,
                title: 'Connectivity',
                value: device?.isOnline == true ? 'Online' : 'Offline',
                unit: '',
                statusLabel: device?.mqttStatus ?? 'simulasi',
                statusTone: device?.isOnline == true
                    ? StatusTone.success
                    : StatusTone.danger,
                subtitle: device?.lastSeen != null
                    ? 'Terlihat ${fmtDateTime(device!.lastSeen!)}'
                    : 'Menunggu telemetri',
                compactValue: true,
              ),
            ],
          ),
          const SizedBox(height: 20),

          // Grafik Riwayat Sensor
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(18),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Riwayat Sensor', style: theme.textTheme.titleMedium),
                    if (sensor?.recordedAt != null)
                      Text(
                        fmtDateTime(sensor!.recordedAt!),
                        style: theme.textTheme.labelSmall,
                      ),
                  ],
                ),
                const SizedBox(height: 14),

                // Pilih metrik
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    for (final m in _metrics)
                      _GlassFilterPill(
                        label: m.$2,
                        selected: _metric == m.$1,
                        onTap: () => setState(() => _metric = m.$1),
                      ),
                  ],
                ),
                const SizedBox(height: 10),

                // Pilih periode
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    for (final p in _periods)
                      _GlassFilterPill(
                        label: p.$2,
                        selected: period == p.$1,
                        subtle: true,
                        onTap: () => ref
                            .read(sensorHistoryPeriodProvider.notifier)
                            .state = p.$1,
                      ),
                  ],
                ),
                const SizedBox(height: 18),

                SizedBox(
                  height: 210,
                  child: historyAsync.when(
                    loading: () => const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                    error: (e, _) => Center(
                      child: Text(
                        'Gagal memuat grafik: $e',
                        style: theme.textTheme.bodySmall,
                      ),
                    ),
                    data: (resp) {
                      if (resp.readings.length < 2) {
                        return Center(
                          child: Text(
                            'Belum cukup data riwayat untuk periode ini.',
                            style: theme.textTheme.bodySmall,
                          ),
                        );
                      }
                      return _SensorLineChart(
                        readings: resp.readings,
                        metric: _metric,
                        isDark: isDark,
                      );
                    },
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  static (StatusTone, String) _rangeStatus(double? v, double min, double max) {
    if (v == null) return (StatusTone.neutral, 'Menunggu');
    if (v < min || v > max) return (StatusTone.warning, 'Di Luar Batas');
    return (StatusTone.success, 'Normal');
  }
}

class _SensorCardTile extends StatelessWidget {
  const _SensorCardTile({
    required this.icon,
    required this.title,
    required this.value,
    required this.unit,
    required this.statusLabel,
    required this.statusTone,
    required this.subtitle,
    this.compactValue = false,
  });

  final IconData icon;
  final String title;
  final String value;
  final String unit;
  final String statusLabel;
  final StatusTone statusTone;
  final String subtitle;
  final bool compactValue;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;

    return GlassCard(
      variant: GlassVariant.frosted,
      padding: const EdgeInsets.all(15),
      radius: 22,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Container(
                width: 32,
                height: 32,
                decoration: BoxDecoration(
                  color: isDark
                      ? const Color(0x0FFFFFFF)
                      : const Color(0x66FFFFFF),
                  borderRadius: BorderRadius.circular(10),
                  border: Border.all(
                    color: isDark
                        ? const Color(0x1AFFFFFF)
                        : const Color(0x1A121418),
                  ),
                ),
                child: Icon(
                  icon,
                  size: 16,
                  color: theme.colorScheme.onSurface,
                ),
              ),
              Flexible(
                child: InlineStatus(label: statusLabel, tone: statusTone),
              ),
            ],
          ),
          Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text(title, style: theme.textTheme.labelMedium),
              const SizedBox(height: 4),
              Row(
                crossAxisAlignment: CrossAxisAlignment.baseline,
                textBaseline: TextBaseline.alphabetic,
                children: [
                  Flexible(
                    child: Text(
                      value,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: compactValue
                          ? theme.textTheme.titleLarge
                          : theme.textTheme.displaySmall?.copyWith(fontSize: 28),
                    ),
                  ),
                  if (unit.isNotEmpty) ...[
                    const SizedBox(width: 4),
                    Text(
                      unit,
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                ],
              ),
              const SizedBox(height: 2),
              Text(
                subtitle,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.labelSmall,
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class _GlassFilterPill extends StatelessWidget {
  const _GlassFilterPill({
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
        padding: EdgeInsets.symmetric(
          horizontal: subtle ? 11 : 13,
          vertical: subtle ? 6 : 7,
        ),
        decoration: BoxDecoration(
          color: bg,
          borderRadius: BorderRadius.circular(AppTokens.radiusPill),
          border: Border.all(color: border),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: subtle ? 12.2 : 12.8,
            fontWeight: FontWeight.w500,
            color: fg,
          ),
        ),
      ),
    );
  }
}

class _SensorLineChart extends StatelessWidget {
  const _SensorLineChart({
    required this.readings,
    required this.metric,
    required this.isDark,
  });

  final List<SensorReading> readings;
  final String metric;
  final bool isDark;

  double _valOf(SensorReading r) => switch (metric) {
    'ph' => r.ph,
    'water' => r.waterLevel,
    _ => r.temperature,
  };

  String _unit() => switch (metric) {
    'ph' => ' pH',
    'water' => '%',
    _ => ' °C',
  };

  @override
  Widget build(BuildContext context) {
    final spots = <FlSpot>[];
    var minY = double.infinity;
    var maxY = -double.infinity;

    for (var i = 0; i < readings.length; i++) {
      final y = _valOf(readings[i]);
      spots.add(FlSpot(i.toDouble(), y));
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
    }

    final pad = ((maxY - minY) * 0.25).clamp(0.5, 10.0);
    final strokeColor = isDark
        ? const Color(0xE6FFFFFF)
        : const Color(0xD9121418);
    final gridColor = isDark
        ? const Color(0x12FFFFFF)
        : const Color(0x14121418);
    final labelColor = isDark
        ? AppTokens.textMutedDark
        : AppTokens.textMutedLight;

    return LineChart(
      LineChartData(
        minY: minY - pad,
        maxY: maxY + pad,
        gridData: FlGridData(
          show: true,
          drawVerticalLine: false,
          getDrawingHorizontalLine: (_) =>
              FlLine(color: gridColor, strokeWidth: 1),
        ),
        borderData: FlBorderData(show: false),
        titlesData: FlTitlesData(
          topTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)),
          rightTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)),
          bottomTitles: const AxisTitles(sideTitles: SideTitles(showTitles: false)),
          leftTitles: AxisTitles(
            sideTitles: SideTitles(
              showTitles: true,
              reservedSize: 40,
              getTitlesWidget: (v, _) => Text(
                metric == 'ph' ? v.toStringAsFixed(1) : v.toStringAsFixed(0),
                style: TextStyle(fontSize: 11, color: labelColor),
              ),
            ),
          ),
        ),
        lineTouchData: LineTouchData(
          touchTooltipData: LineTouchTooltipData(
            getTooltipColor: (_) => isDark
                ? const Color(0xEB181B1F)
                : const Color(0xF5FFFFFF),
            getTooltipItems: (touchedSpots) => touchedSpots.map((s) {
              final idx = s.x.round().clamp(0, readings.length - 1);
              final r = readings[idx];
              final timeStr = r.recordedAt != null ? fmtDateTime(r.recordedAt!) : '';
              final valStr = metric == 'ph'
                  ? s.y.toStringAsFixed(2)
                  : s.y.toStringAsFixed(1);
              return LineTooltipItem(
                '$valStr${_unit()}\n$timeStr',
                TextStyle(
                  fontSize: 12,
                  fontWeight: FontWeight.w500,
                  color: isDark ? Colors.white : const Color(0xFF121418),
                ),
              );
            }).toList(),
          ),
        ),
        lineBarsData: [
          LineChartBarData(
            spots: spots,
            isCurved: true,
            curveSmoothness: 0.32,
            color: strokeColor,
            barWidth: 2.2,
            dotData: const FlDotData(show: false),
            belowBarData: BarAreaData(
              show: true,
              gradient: LinearGradient(
                begin: Alignment.topCenter,
                end: Alignment.bottomCenter,
                colors: [
                  strokeColor.withValues(alpha: isDark ? 0.18 : 0.14),
                  strokeColor.withValues(alpha: 0.0),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
