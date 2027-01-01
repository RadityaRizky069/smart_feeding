import 'dart:async';

import 'package:fl_chart/fl_chart.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/analytics.dart';
import '../../models/sensor.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../dashboard/dashboard_provider.dart';
import '../realtime/realtime_providers.dart';

final sensorHistoryPeriodProvider = StateProvider<String>((_) => '10m');
final _liveTick = StreamProvider.autoDispose<int>(
  (_) => Stream.periodic(const Duration(seconds: 5), (tick) => tick),
);

final sensorHistoryProvider = FutureProvider.autoDispose<SensorHistoryResponse>(
  (ref) {
    final period = ref.watch(sensorHistoryPeriodProvider);
    ref.watch(dashboardRefreshTickProvider);
    ref.watch(deviceProvider.select((d) => d?.mode));
    final timer = Timer(const Duration(minutes: 2), ref.invalidateSelf);
    ref.onDispose(timer.cancel);
    return ref.watch(aquasenseApiProvider).sensorHistory(period);
  },
);

final sensorSummaryPeriodProvider = StateProvider<String>((_) => '24h');

final sensorSummaryProvider = FutureProvider.autoDispose<SensorSummaryResponse>(
  (ref) {
    final period = ref.watch(sensorSummaryPeriodProvider);
    ref.watch(dashboardRefreshTickProvider);
    final timer = Timer(const Duration(minutes: 2), ref.invalidateSelf);
    ref.onDispose(timer.cancel);
    return ref.watch(aquasenseApiProvider).sensorSummary(period);
  },
);

/// Live sensor updates are merged locally, independent of HTTP history.
class MonitoringPage extends ConsumerStatefulWidget {
  const MonitoringPage({super.key});

  @override
  ConsumerState<MonitoringPage> createState() => _MonitoringPageState();
}

class _MonitoringPageState extends ConsumerState<MonitoringPage> {
  String _metric = 'water';
  String _summaryMetric = 'temperature';

  static const _periods = <(String, String)>[
    ('10m', 'Live 10 Menit'),
    ('1h', '1 Jam'),
    ('6h', '6 Jam'),
    ('24h', '24 Jam'),
    ('7d', '7 Hari'),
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
    if (period == '10m') ref.watch(_liveTick);
    final now = DateTime.now();
    final summaryPeriod = ref.watch(sensorSummaryPeriodProvider);
    final summaryAsync = ref.watch(sensorSummaryProvider);
    final summary = summaryAsync.valueOrNull?.period == summaryPeriod
        ? summaryAsync.valueOrNull
        : null;
    final historyAsync = ref.watch(sensorHistoryProvider);
    final snapshot = historyAsync.valueOrNull;
    final readings = chartReadings(
      snapshot?.period == period ? snapshot!.readings : const <SensorReading>[],
      ref.watch(recentSensorsProvider),
      period,
      now,
    );

    const metrics = [
      ('temp', 'Suhu', '°C'),
      ('tds', 'TDS', 'ppm'),
      ('turbidity', 'Turbidity', '%'),
      ('water', 'Level Air', '%'),
      ('soil', 'Soil Moisture', '%'),
      ('weight', 'Berat', 'g'),
    ];
    final activeMetric = metrics.any((m) => m.$1 == _metric) ? _metric : 'temp';
    final temp = sensor?.temperature;
    final wl = sensor?.waterLevel;
    final turb = sensor?.turbidity;
    final tStatus = _rangeStatus(
      temp,
      settings?.tempMin ?? 25,
      settings?.tempMax ?? 29,
    );
    final wStatus = _rangeStatus(
      wl,
      settings?.waterLevelMin ?? 70,
      settings?.waterLevelMax ?? 95,
    );

    return RefreshIndicator(
      onRefresh: () async {
        ref.invalidate(dashboardProvider);
        ref.invalidate(sensorHistoryProvider);
        ref.invalidate(sensorSummaryProvider);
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
              const StatusBadge(
                label: 'ThingSpeak',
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
              for (final item in [
                ('TDS', sensor?.tds, 'ppm', Icons.science_outlined),
                (
                  'Soil Moisture',
                  sensor?.soilMoisture,
                  '%',
                  Icons.water_drop_outlined,
                ),
                ('Berat', sensor?.weight, 'g', Icons.scale_outlined),
              ])
                _SensorCardTile(
                  icon: item.$4,
                  title: item.$1,
                  value: item.$2?.toStringAsFixed(1) ?? 'N/A',
                  unit: item.$3,
                  statusLabel: item.$2 == null ? 'N/A' : 'Terbaca',
                  statusTone: item.$2 == null
                      ? StatusTone.neutral
                      : StatusTone.success,
                  subtitle: 'ThingSpeak',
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
                unit: '%',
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
              _SensorCardTile(
                icon: Icons.wifi_rounded,
                title: 'Connectivity',
                value: device?.isOnline == true ? 'Online' : 'Offline',
                unit: '',
                statusLabel: 'ThingSpeak',
                statusTone: device?.isOnline == true
                    ? StatusTone.success
                    : StatusTone.danger,
                subtitle: device?.lastSeen != null
                    ? 'Terlihat ${fmtDateTime(device!.lastSeen!, wib: true)}'
                    : 'Menunggu telemetri',
                compactValue: true,
              ),
            ],
          ),
          const SizedBox(height: 20),

          // Ringkasan Puncak & Rentang Metrik
          _PeakAnalyticsSection(
            period: summaryPeriod,
            summary: summary,
            isLoading: summaryAsync.isLoading,
            hasError: summaryAsync.hasError,
            onPeriod: (p) =>
                ref.read(sensorSummaryPeriodProvider.notifier).state = p,
            onRetry: () => ref.invalidate(sensorSummaryProvider),
            selectedMetric: _summaryMetric,
            onMetric: (m) => setState(() => _summaryMetric = m),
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
                    Expanded(
                      child: Text(
                        'Grafik Sensor',
                        style: theme.textTheme.titleMedium,
                      ),
                    ),
                    if (sensor?.recordedAt != null)
                      Text(
                        fmtSensorTime(sensor!.recordedAt),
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
                    for (final m in metrics)
                      _GlassFilterPill(
                        label: m.$2,
                        selected: activeMetric == m.$1,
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
                        onTap: () =>
                            ref
                                    .read(sensorHistoryPeriodProvider.notifier)
                                    .state =
                                p.$1,
                      ),
                  ],
                ),
                const SizedBox(height: 18),

                SizedBox(
                  height: 210,
                  child: readings.isNotEmpty
                      ? _SensorLineChart(
                          readings: readings,
                          liveEnd: period == '10m' ? now : null,
                          metric: activeMetric,
                          isDark: isDark,
                        )
                      : Center(
                          child: historyAsync.isLoading
                              ? const CircularProgressIndicator(strokeWidth: 2)
                              : Text(
                                  historyAsync.hasError
                                      ? 'Riwayat belum tersedia. Menunggu data sensor.'
                                      : 'Menunggu pembacaan sensor dalam periode ini.',
                                ),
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
                child: Icon(icon, size: 16, color: theme.colorScheme.onSurface),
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
                          : theme.textTheme.displaySmall?.copyWith(
                              fontSize: 28,
                            ),
                    ),
                  ),
                  if (unit.isNotEmpty) ...[
                    const SizedBox(width: 4),
                    Text(unit, style: theme.textTheme.bodySmall),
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

    return Semantics(
      button: true,
      selected: selected,
      label: label,
      excludeSemantics: true,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: onTap,
        child: SizedBox(
          height: 44,
          child: Center(
            widthFactor: 1,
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
          ),
        ),
      ),
    );
  }
}

class _SensorLineChart extends StatelessWidget {
  const _SensorLineChart({
    required this.readings,
    required this.liveEnd,
    required this.metric,
    required this.isDark,
  });

  final List<SensorReading> readings;
  final DateTime? liveEnd;
  final String metric;
  final bool isDark;

  double? _valOf(SensorReading r) => switch (metric) {
    'tds' => r.tds,
    'turbidity' => r.turbidity,
    'soil' => r.soilMoisture,
    'weight' => r.weight,
    'ph' => r.ph,
    'water' => r.waterLevel,
    _ => r.temperature,
  };

  String _unit() => switch (metric) {
    'tds' => ' ppm',
    'turbidity' || 'soil' => '%',
    'weight' => ' g',
    'ph' => ' pH',
    'water' => '%',
    _ => ' °C',
  };

  @override
  Widget build(BuildContext context) {
    final spots = <FlSpot>[];
    final plotted = <SensorReading>[];
    var minY = double.infinity;
    var maxY = -double.infinity;

    for (var i = 0; i < readings.length; i++) {
      final y = _valOf(readings[i]);
      if (y == null) continue;
      final age = liveEnd?.difference(readings[i].recordedAt!).inMilliseconds;
      final x = age == null
          ? i.toDouble()
          : (600 - age / 1000).clamp(0, 600).toDouble();
      spots.add(FlSpot(x, y));
      plotted.add(readings[i]);
      if (y < minY) minY = y;
      if (y > maxY) maxY = y;
    }

    if (spots.isEmpty) {
      return const Center(child: Text('Menunggu pembacaan sensor.'));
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
        minX: liveEnd != null
            ? 0.0
            : spots.length == 1
            ? spots.first.x - 1
            : null,
        maxX: liveEnd != null
            ? 600.0
            : spots.length == 1
            ? spots.first.x + 1
            : null,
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
          topTitles: const AxisTitles(
            sideTitles: SideTitles(showTitles: false),
          ),
          rightTitles: const AxisTitles(
            sideTitles: SideTitles(showTitles: false),
          ),
          bottomTitles: const AxisTitles(
            sideTitles: SideTitles(showTitles: false),
          ),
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
            getTooltipColor: (_) =>
                isDark ? const Color(0xEB181B1F) : const Color(0xF5FFFFFF),
            getTooltipItems: (touchedSpots) => touchedSpots.map((s) {
              final r = plotted[s.spotIndex.clamp(0, plotted.length - 1)];
              final timeStr = fmtSensorTime(r.recordedAt);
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
            dotData: FlDotData(show: spots.length == 1),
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

class _PeakAnalyticsSection extends StatelessWidget {
  const _PeakAnalyticsSection({
    required this.period,
    required this.summary,
    required this.isLoading,
    required this.hasError,
    required this.onPeriod,
    required this.onRetry,
    required this.selectedMetric,
    required this.onMetric,
  });

  final String period;
  final SensorSummaryResponse? summary;
  final bool isLoading;
  final bool hasError;
  final ValueChanged<String> onPeriod;
  final VoidCallback onRetry;
  final String selectedMetric;
  final ValueChanged<String> onMetric;

  static const _periods = <(String, String)>[
    ('24h', '24 Jam'),
    ('7d', '7 Hari'),
    ('30d', '30 Hari'),
  ];

  static const _metricLabels = <String, String>{
    'temperature': 'Suhu',
    'tds': 'TDS',
    'turbidity': 'Turbidity',
    'water_level': 'Level Air',
    'soil_moisture': 'Soil Moisture',
    'weight': 'Berat',
  };

  static const _metricOrder = [
    'temperature',
    'tds',
    'turbidity',
    'water_level',
    'soil_moisture',
    'weight',
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final data = summary;
    final isRefreshing = isLoading && data != null;

    return GlassCard(
      variant: GlassVariant.frosted,
      padding: const EdgeInsets.all(18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  'Puncak & Rentang Metrik',
                  style: theme.textTheme.titleMedium,
                ),
              ),
              if (isRefreshing)
                const SizedBox(
                  width: 14,
                  height: 14,
                  child: CircularProgressIndicator(strokeWidth: 2),
                ),
            ],
          ),
          const SizedBox(height: 4),
          Text(
            'Nilai puncak, terendah, dan rata-rata seluruh sensor pada jendela bergulir WIB.',
            style: theme.textTheme.labelSmall,
          ),
          const SizedBox(height: 4),
          Wrap(
            spacing: 8,
            runSpacing: 0,
            children: [
              for (final p in _periods)
                _GlassFilterPill(
                  label: p.$2,
                  selected: period == p.$1,
                  subtle: true,
                  onTap: () => onPeriod(p.$1),
                ),
            ],
          ),
          const SizedBox(height: 14),
          if (data == null)
            if (isLoading)
              const Padding(
                padding: EdgeInsets.symmetric(vertical: 28),
                child: Center(child: CircularProgressIndicator(strokeWidth: 2)),
              )
            else
              Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    hasError
                        ? 'Ringkasan puncak belum dapat dimuat. Periksa koneksi ke server lalu coba lagi.'
                        : 'Ringkasan puncak belum tersedia.',
                    style: theme.textTheme.bodySmall,
                  ),
                  const SizedBox(height: 10),
                  _GlassFilterPill(
                    label: 'Coba lagi',
                    selected: false,
                    onTap: onRetry,
                  ),
                ],
              )
          else
            ..._buildSummary(theme, isDark, data),
        ],
      ),
    );
  }

  List<Widget> _buildSummary(
    ThemeData theme,
    bool isDark,
    SensorSummaryResponse data,
  ) {
    final hourly = data.period == '24h';
    final warningColor = isDark
        ? AppTokens.warningDark
        : AppTokens.warningLight;
    final children = <Widget>[];

    final from = data.from;
    final to = data.to;
    if (from != null && to != null) {
      final covered = data.coveredFrom;
      final partialCoverage =
          covered != null && covered.difference(from).inMinutes > 30;
      children.add(
        Text(
          partialCoverage
              ? 'Jendela ${fmtDateTime(from, wib: true)} sampai ${fmtDateTime(to, wib: true)} WIB. Data mulai ${fmtDateTime(covered, wib: true)} WIB.'
              : 'Jendela ${fmtDateTime(from, wib: true)} sampai ${fmtDateTime(to, wib: true)} WIB.',
          style: theme.textTheme.labelSmall,
        ),
      );
    }

    if (!data.complete) {
      children.add(
        Container(
          width: double.infinity,
          margin: const EdgeInsets.only(top: 8),
          padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
          decoration: BoxDecoration(
            color: warningColor.withValues(alpha: isDark ? 0.10 : 0.12),
            borderRadius: BorderRadius.circular(AppTokens.radiusSm),
            border: Border.all(color: warningColor.withValues(alpha: 0.28)),
          ),
          child: Text(
            data.coveredFrom != null
                ? 'Data belum lengkap. Riwayat ThingSpeak baru tersedia mulai ${fmtDateTime(data.coveredFrom, wib: true)} WIB.'
                : 'Data belum lengkap. Riwayat ThingSpeak untuk jendela ini belum dapat dimuat.',
            style: theme.textTheme.labelSmall?.copyWith(color: warningColor),
          ),
        ),
      );
    }

    if (hasError) {
      children.add(
        Padding(
          padding: const EdgeInsets.only(top: 8),
          child: Text(
            'Gagal memperbarui ringkasan. Menampilkan data terakhir.',
            style: theme.textTheme.labelSmall?.copyWith(color: warningColor),
          ),
        ),
      );
    }

    if (data.coveredFrom == null || data.metrics.isEmpty) {
      children.add(
        Padding(
          padding: const EdgeInsets.symmetric(vertical: 20),
          child: Center(
            child: Text(
              'Belum ada pembacaan sensor pada rentang ini.',
              style: theme.textTheme.bodySmall,
            ),
          ),
        ),
      );
      return children;
    }

    final metrics = <MetricSummary>[];
    for (final key in _metricOrder) {
      for (final metric in data.metrics) {
        if (metric.metric == key) metrics.add(metric);
      }
    }
    for (final metric in data.metrics) {
      if (!_metricOrder.contains(metric.metric)) metrics.add(metric);
    }

    children.add(const SizedBox(height: 12));
    children.add(
      LayoutBuilder(
        builder: (context, constraints) {
          final tileWidth = (constraints.maxWidth - 10) / 2;
          return Wrap(
            spacing: 10,
            runSpacing: 10,
            children: [
              for (final metric in metrics)
                SizedBox(
                  width: tileWidth,
                  child: _PeakMetricTile(
                    label: _metricLabels[metric.metric] ?? metric.metric,
                    metric: metric,
                    isDark: isDark,
                  ),
                ),
            ],
          );
        },
      ),
    );

    final selected = metrics.any((m) => m.metric == selectedMetric)
        ? selectedMetric
        : metrics.first.metric;
    children.add(const SizedBox(height: 18));
    children.add(
      Text(
        'Grafik Puncak per ${hourly ? 'Jam' : 'Hari'} (WIB)',
        style: theme.textTheme.titleSmall,
      ),
    );
    children.add(const SizedBox(height: 8));
    children.add(
      Wrap(
        spacing: 8,
        runSpacing: 0,
        children: [
          for (final metric in metrics)
            _GlassFilterPill(
              label: _metricLabels[metric.metric] ?? metric.metric,
              selected: selected == metric.metric,
              subtle: true,
              onTap: () => onMetric(metric.metric),
            ),
        ],
      ),
    );
    children.add(const SizedBox(height: 12));
    final active = metrics.firstWhere((m) => m.metric == selected);
    children.add(
      _PeakBucketChart(
        metric: active,
        label: _metricLabels[active.metric] ?? active.metric,
        hourly: hourly,
        isDark: isDark,
      ),
    );
    children.add(const SizedBox(height: 6));
    children.add(
      Text(
        'Batang paling terang adalah puncak. Ketuk batang untuk melihat nilai tertinggi, terendah, dan rata-rata tiap ${hourly ? 'jam' : 'hari'}.',
        style: theme.textTheme.labelSmall,
      ),
    );
    return children;
  }
}

class _PeakMetricTile extends StatelessWidget {
  const _PeakMetricTile({
    required this.label,
    required this.metric,
    required this.isDark,
  });

  final String label;
  final MetricSummary metric;
  final bool isDark;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final peak = metric.max;
    final peakText = peak == null ? 'N/A' : peak.value.toStringAsFixed(1);
    final peakWhen = peak == null
        ? 'Belum ada data'
        : fmtWibDateTime(peak.recordedAt);
    final minText = metric.min == null
        ? '-'
        : metric.min!.value.toStringAsFixed(1);
    final avgText = metric.avg == null ? '-' : metric.avg!.toStringAsFixed(1);

    return Container(
      padding: const EdgeInsets.all(12),
      decoration: BoxDecoration(
        color: isDark ? const Color(0x0AFFFFFF) : const Color(0x66FFFFFF),
        borderRadius: BorderRadius.circular(AppTokens.radiusSm + 2),
        border: Border.all(
          color: isDark ? const Color(0x1AFFFFFF) : const Color(0x1A121418),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  label,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.labelMedium,
                ),
              ),
              const SizedBox(width: 6),
              Text(metric.unit, style: theme.textTheme.labelSmall),
            ],
          ),
          const SizedBox(height: 6),
          Row(
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            children: [
              Flexible(
                child: Text(
                  peakText,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: theme.textTheme.headlineSmall?.copyWith(
                    fontWeight: FontWeight.w500,
                  ),
                ),
              ),
              if (peak != null) ...[
                const SizedBox(width: 4),
                Text(metric.unit, style: theme.textTheme.labelSmall),
              ],
            ],
          ),
          const SizedBox(height: 2),
          Text(
            peakWhen,
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.labelSmall,
          ),
          const SizedBox(height: 8),
          Text(
            'Terendah $minText ${metric.unit}',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.labelSmall,
          ),
          const SizedBox(height: 2),
          Text(
            'Rata-rata $avgText ${metric.unit}',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.labelSmall,
          ),
        ],
      ),
    );
  }
}

class _PeakBucketChart extends StatelessWidget {
  const _PeakBucketChart({
    required this.metric,
    required this.label,
    required this.hourly,
    required this.isDark,
  });

  final MetricSummary metric;
  final String label;
  final bool hourly;
  final bool isDark;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final series = metric.series;
    final values = [
      for (final bucket in series)
        if (bucket.max != null) bucket.max!,
    ];
    final peak = metric.max;
    if (series.isEmpty || values.isEmpty) {
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: 18),
        child: Text(
          'Belum ada pembacaan untuk metrik ini pada rentang ini.',
          style: theme.textTheme.labelSmall,
        ),
      );
    }

    final maxV = values.reduce((a, b) => a > b ? a : b);
    final minV = values.reduce((a, b) => a < b ? a : b);
    final low = minV < 0 ? minV : 0.0;
    final high = maxV > 0 ? maxV : 0.0;
    final rawSpan = high - low;
    final span = rawSpan.abs() < 1e-9 ? 1.0 : rawSpan;
    final top = high + span * 0.14;

    var peakIdx = 0;
    for (var i = 0; i < series.length; i++) {
      final v = series[i].max;
      if (v != null && (v - maxV).abs() < 1e-9) {
        peakIdx = i;
        break;
      }
    }

    final accent = isDark ? Colors.white : const Color(0xFF121418);
    final highlight = accent.withValues(alpha: isDark ? 0.92 : 0.88);
    final muted = accent.withValues(alpha: isDark ? 0.26 : 0.22);
    final gridColor = isDark
        ? const Color(0x12FFFFFF)
        : const Color(0x14121418);
    final labelColor = isDark
        ? AppTokens.textMutedDark
        : AppTokens.textMutedLight;
    final tooltipBg = isDark
        ? const Color(0xEB181B1F)
        : const Color(0xF5FFFFFF);
    final tooltipFg = isDark ? Colors.white : const Color(0xFF121418);
    final barWidth = series.length >= 20
        ? 5.5
        : series.length >= 12
        ? 8.0
        : 16.0;
    final ticks = bucketTicks(series.length).toSet();

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: theme.textTheme.titleSmall),
        const SizedBox(height: 2),
        Text(
          peak == null
              ? 'Belum ada data'
              : 'Puncak ${peak.value.toStringAsFixed(1)} ${metric.unit} · ${fmtWibDateTime(peak.recordedAt)}',
          style: theme.textTheme.labelSmall,
        ),
        const SizedBox(height: 10),
        SizedBox(
          height: 200,
          child: BarChart(
            BarChartData(
              minY: low,
              maxY: top,
              alignment: BarChartAlignment.spaceAround,
              barTouchData: BarTouchData(
                touchTooltipData: BarTouchTooltipData(
                  tooltipRoundedRadius: 12,
                  maxContentWidth: 220,
                  getTooltipColor: (_) => tooltipBg,
                  fitInsideHorizontally: true,
                  fitInsideVertically: true,
                  getTooltipItem: (group, groupIndex, rod, rodIndex) {
                    final bucket = series[group.x];
                    final lines = <String>[
                      '${fmtBucketFull(bucket.bucketStart, hourly: hourly)}${group.x == peakIdx ? ' · Puncak' : ''}',
                    ];
                    if (bucket.max == null) {
                      lines.add('Tidak ada pembacaan');
                    } else {
                      lines.add(
                        'Maks ${bucket.max!.toStringAsFixed(1)} ${metric.unit}',
                      );
                      lines.add(
                        'Min ${bucket.min?.toStringAsFixed(1) ?? '-'} ${metric.unit} · Rata-rata ${bucket.avg?.toStringAsFixed(1) ?? '-'} ${metric.unit}',
                      );
                      lines.add('${bucket.count} bacaan');
                    }
                    return BarTooltipItem(
                      lines.join('\n'),
                      TextStyle(
                        fontSize: 11.5,
                        height: 1.4,
                        fontWeight: FontWeight.w500,
                        color: tooltipFg,
                      ),
                    );
                  },
                ),
              ),
              gridData: FlGridData(
                show: true,
                drawVerticalLine: false,
                horizontalInterval: span / 2,
                getDrawingHorizontalLine: (_) =>
                    FlLine(color: gridColor, strokeWidth: 1),
              ),
              borderData: FlBorderData(show: false),
              titlesData: FlTitlesData(
                topTitles: const AxisTitles(
                  sideTitles: SideTitles(showTitles: false),
                ),
                rightTitles: const AxisTitles(
                  sideTitles: SideTitles(showTitles: false),
                ),
                leftTitles: const AxisTitles(
                  sideTitles: SideTitles(showTitles: false),
                ),
                bottomTitles: AxisTitles(
                  sideTitles: SideTitles(
                    showTitles: true,
                    reservedSize: 24,
                    interval: 1,
                    getTitlesWidget: (value, meta) {
                      final i = value.round();
                      if (value != i.toDouble() || !ticks.contains(i)) {
                        return const SizedBox.shrink();
                      }
                      return SideTitleWidget(
                        axisSide: meta.axisSide,
                        space: 6,
                        child: Text(
                          fmtBucketAxis(series[i].bucketStart, hourly: hourly),
                          style: TextStyle(fontSize: 10.5, color: labelColor),
                        ),
                      );
                    },
                  ),
                ),
              ),
              barGroups: [
                for (var i = 0; i < series.length; i++)
                  BarChartGroupData(
                    x: i,
                    barRods: [
                      BarChartRodData(
                        toY: series[i].max ?? 0,
                        width: barWidth,
                        color: i == peakIdx ? highlight : muted,
                        borderRadius: BorderRadius.vertical(
                          top: Radius.circular(barWidth >= 12 ? 4 : 2),
                        ),
                      ),
                    ],
                  ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}
