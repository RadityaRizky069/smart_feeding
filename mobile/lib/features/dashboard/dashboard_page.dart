import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../models/enums.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/liquid_switch.dart';
import '../../shared/widgets/status_badge.dart';
import '../aquarium/aquarium_canvas.dart';
import '../aquarium/aquascape_studio.dart';
import '../realtime/realtime_providers.dart';
import 'dashboard_provider.dart';

/// Overview — replika 1:1 dari `frontend/src/pages/overview.rs` (AquaSense V7):
/// 1. Header nama akuarium + tombol Edit Aquarium
/// 2. Visualisasi Aquascape 60 FPS + Aquascape Studio interaktif
/// 3. Unified Breathable Metric Shelf (Temperature, pH, Water Level)
/// 4. Dua kartu otomatisasi (Automatic Feeding & Automatic Water Change)
class DashboardPage extends ConsumerStatefulWidget {
  const DashboardPage({super.key});

  @override
  ConsumerState<DashboardPage> createState() => _DashboardPageState();
}

class _DashboardPageState extends ConsumerState<DashboardPage> {
  bool _togglingFeed = false;
  bool _togglingWater = false;

  void _toast(ToastKind kind, String title, String body) {
    ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  Future<void> _toggleAutoFeeding() async {
    final feeding = ref.read(feedingProvider);
    if (feeding == null || _togglingFeed) return;
    setState(() => _togglingFeed = true);
    try {
      final next = !feeding.autoEnabled;
      final updated = await ref
          .read(aquasenseApiProvider)
          .toggleFeedingAuto(next);
      ref.read(feedingProvider.notifier).state = updated;
      _toast(
        ToastKind.success,
        'Automatic Feeding',
        next ? 'Diaktifkan.' : 'Dinonaktifkan.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Mengubah Status', e.message);
    } finally {
      if (mounted) setState(() => _togglingFeed = false);
    }
  }

  Future<void> _toggleAutoWater() async {
    final wc = ref.read(waterChangeProvider);
    if (wc == null || _togglingWater) return;
    setState(() => _togglingWater = true);
    try {
      final next = !wc.autoEnabled;
      final updated = await ref
          .read(aquasenseApiProvider)
          .toggleWaterChangeAuto(next);
      ref.read(waterChangeProvider.notifier).state = updated;
      _toast(
        ToastKind.success,
        'Automatic Water Change',
        next ? 'Diaktifkan.' : 'Dinonaktifkan.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Mengubah Status', e.message);
    } finally {
      if (mounted) setState(() => _togglingWater = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final dash = ref.watch(dashboardProvider);

    final sensor = ref.watch(latestSensorProvider);
    final settings = ref.watch(settingsProvider) ?? dash.valueOrNull?.settings;
    final feeding = ref.watch(feedingProvider);
    final wc = ref.watch(waterChangeProvider);
    final stale = ref.watch(dataStaleProvider);
    final reduceMotion = ref.watch(reduceMotionProvider);

    final savedObjects = ref.watch(aquascapeObjectsProvider);
    final studio = ref.watch(aquascapeStudioProvider);
    final studioCtrl = ref.read(aquascapeStudioProvider.notifier);

    if (dash.isLoading && dash.valueOrNull == null) {
      return const Center(child: CircularProgressIndicator(strokeWidth: 2));
    }

    final error = dash.error;
    final temp = sensor?.temperature;
    final ph = sensor?.ph;
    final wl = sensor?.waterLevel;

    final tMin = settings?.tempMin ?? 25.0;
    final tMax = settings?.tempMax ?? 29.0;
    final (tTone, tLabel) = temp == null
        ? (StatusTone.neutral, 'Menunggu Data')
        : (temp < tMin || temp > tMax)
        ? (StatusTone.warning, 'Di Luar Batas')
        : (StatusTone.success, 'Normal');

    final pMin = settings?.phMin ?? 6.5;
    final pMax = settings?.phMax ?? 7.8;
    final (pTone, pLabel) = ph == null
        ? (StatusTone.neutral, 'Menunggu Data')
        : (ph < pMin || ph > pMax)
        ? (StatusTone.warning, 'Peringatan')
        : (StatusTone.success, 'Stabil');

    final wMin = settings?.waterLevelMin ?? 70.0;
    final wMax = settings?.waterLevelMax ?? 95.0;
    final (wTone, wLabel) = wl == null
        ? (StatusTone.neutral, 'Menunggu Data')
        : wl < wMin
        ? (StatusTone.warning, 'Rendah')
        : wl > wMax
        ? (StatusTone.danger, 'Tinggi')
        : (StatusTone.success, 'Optimal');

    final aquariumTitle = settings?.aquariumName.isNotEmpty == true
        ? settings!.aquariumName
        : 'AquaSense Reef Studio';

    final feedNextTxt = feeding?.nextSchedule != null
        ? 'Jadwal berikutnya ${feeding!.nextSchedule!.timeHhmm}'
        : 'Belum ada jadwal aktif';

    final wcSubtitle = (wc != null && wc.state.isActive)
        ? '${wc.state.label} (${wc.progressPercent.toStringAsFixed(0)}%)'
        : wc?.nextSchedule != null
        ? 'Jadwal berikutnya ${wc!.nextSchedule!.timeHhmm} (${wc.nextSchedule!.targetChangePercent.toStringAsFixed(0)}%)'
        : 'Belum ada jadwal aktif';

    return RefreshIndicator(
      onRefresh: () async {
        ref.read(aquascapeLoadedProvider.notifier).state = false;
        ref.invalidate(dashboardProvider);
      },
      child: ListView(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 108),
        children: [
          // Stale banner (sama seperti .stale-banner di web)
          if (stale) ...[
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
              decoration: BoxDecoration(
                color: statusColor(
                  context,
                  StatusTone.danger,
                ).withValues(alpha: 0.10),
                borderRadius: BorderRadius.circular(AppTokens.radiusMd),
                border: Border.all(
                  color: statusColor(
                    context,
                    StatusTone.danger,
                  ).withValues(alpha: 0.28),
                ),
              ),
              child: Row(
                children: [
                  Expanded(
                    child: Text(
                      'Data sensor sedang menunggu pembaruan WebSocket.',
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: statusColor(context, StatusTone.danger),
                      ),
                    ),
                  ),
                  const SizedBox(width: 8),
                  AppButton(
                    label: 'Muat Ulang',
                    small: true,
                    onPressed: () => ref.invalidate(dashboardProvider),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
          ],

          // Header judul akuarium + tombol Edit Aquarium
          Row(
            crossAxisAlignment: CrossAxisAlignment.center,
            children: [
              Expanded(
                child: Text(
                  aquariumTitle,
                  style: theme.textTheme.headlineSmall,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              const SizedBox(width: 10),
              if (!studio.editMode)
                AppButton(
                  label: 'Edit Aquarium',
                  icon: Icons.edit_outlined,
                  small: true,
                  onPressed: studioCtrl.enter,
                )
              else
                const StatusBadge(
                  label: 'Aquascape Studio',
                  tone: StatusTone.info,
                ),
            ],
          ),
          const SizedBox(height: 18),

          if (error != null) ...[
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
            ),
            const SizedBox(height: 18),
          ],

          // 1. Focal Centerpiece: Wide Immersive Tropical Aquascape + Studio Dock
          Container(
            decoration: BoxDecoration(
              color: AppTokens.tankFrameBg,
              borderRadius: BorderRadius.circular(26),
              border: Border.all(
                color: studio.editMode
                    ? const Color(0x3DFFFFFF)
                    : (isDark
                          ? const Color(0x24FFFFFF)
                          : const Color(0x24121418)),
              ),
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(alpha: isDark ? 0.34 : 0.14),
                  blurRadius: 42,
                  offset: const Offset(0, 18),
                ),
              ],
            ),
            child: ClipRRect(
              borderRadius: BorderRadius.circular(25),
              child: Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  AquariumCanvas(
                    waterLevel: wl ?? 0.0,
                    objects: studio.editMode
                        ? studio.draftObjects
                        : savedObjects,
                    feedingActive: feeding?.runState == FeedingRunState.feeding,
                    reduceMotion: reduceMotion,
                    editMode: studio.editMode,
                    selectedId: studio.selectedId,
                    onSelect: studioCtrl.select,
                    onCommit: (objs, sel) =>
                        studioCtrl.commitMutation(objs, selectedId: sel),
                  ),
                  if (studio.editMode)
                    AquascapeStudioDock(
                      onError: (msg) =>
                          _toast(ToastKind.danger, 'Gagal Menyimpan', msg),
                    ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 20),

          // 2. Unified Breathable Liquid Glass Metric Shelf (Temperature, pH, Water Level)
          GlassCard(
            variant: GlassVariant.frosted,
            padding: EdgeInsets.zero,
            radius: 26,
            child: Opacity(
              opacity: stale ? 0.58 : 1.0,
              child: Column(
                children: [
                  _MetricShelfCell(
                    label: 'Temperature',
                    value: temp?.toStringAsFixed(1) ?? '--',
                    unit: '°C',
                    statusLabel: tLabel,
                    statusTone: tTone,
                  ),
                  _HairlineDivider(isDark: isDark),
                  _MetricShelfCell(
                    label: 'pH',
                    value: ph?.toStringAsFixed(2) ?? '--',
                    unit: '',
                    statusLabel: pLabel,
                    statusTone: pTone,
                  ),
                  _HairlineDivider(isDark: isDark),
                  _MetricShelfCell(
                    label: 'Water Level',
                    value: wl?.toStringAsFixed(1) ?? '--',
                    unit: '%',
                    statusLabel: wLabel,
                    statusTone: wTone,
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 18),

          // 3. Automatic Feeding Card
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(
                      'Automatic Feeding',
                      style: theme.textTheme.titleMedium,
                    ),
                    LiquidSwitch(
                      value: feeding?.autoEnabled ?? false,
                      semanticLabel: 'Aktifkan Automatic Feeding',
                      onChanged: _togglingFeed
                          ? null
                          : (_) => _toggleAutoFeeding(),
                    ),
                  ],
                ),
                const SizedBox(height: 16),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        feedNextTxt,
                        style: theme.textTheme.bodySmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    const SizedBox(width: 10),
                    AppButton(
                      label: 'Atur Feeding',
                      variant: AppButtonVariant.primary,
                      small: true,
                      onPressed: () =>
                          ref.read(shellNavIndexProvider.notifier).state = 2,
                    ),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: 14),

          // 4. Automatic Water Change Card
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(
                      'Automatic Water Change',
                      style: theme.textTheme.titleMedium,
                    ),
                    LiquidSwitch(
                      value: wc?.autoEnabled ?? false,
                      semanticLabel: 'Aktifkan Automatic Water Change',
                      onChanged: _togglingWater
                          ? null
                          : (_) => _toggleAutoWater(),
                    ),
                  ],
                ),
                const SizedBox(height: 16),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        wcSubtitle,
                        style: theme.textTheme.bodySmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ),
                    const SizedBox(width: 10),
                    AppButton(
                      label: 'Atur Air',
                      variant: AppButtonVariant.primary,
                      small: true,
                      onPressed: () =>
                          ref.read(shellNavIndexProvider.notifier).state = 3,
                    ),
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

class _MetricShelfCell extends StatelessWidget {
  const _MetricShelfCell({
    required this.label,
    required this.value,
    required this.unit,
    required this.statusLabel,
    required this.statusTone,
  });

  final String label;
  final String value;
  final String unit;
  final String statusLabel;
  final StatusTone statusTone;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20, vertical: 18),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Text(
                label,
                style: theme.textTheme.bodySmall?.copyWith(
                  fontWeight: FontWeight.w400,
                ),
              ),
              InlineStatus(label: statusLabel, tone: statusTone),
            ],
          ),
          const SizedBox(height: 8),
          Row(
            crossAxisAlignment: CrossAxisAlignment.baseline,
            textBaseline: TextBaseline.alphabetic,
            children: [
              Text(value, style: theme.textTheme.displaySmall),
              if (unit.isNotEmpty) ...[
                const SizedBox(width: 5),
                Text(
                  unit,
                  style: theme.textTheme.titleMedium?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                    fontWeight: FontWeight.w400,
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

class _HairlineDivider extends StatelessWidget {
  const _HairlineDivider({required this.isDark});

  final bool isDark;

  @override
  Widget build(BuildContext context) {
    final mid = isDark ? const Color(0x1AFFFFFF) : const Color(0x1A121418);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 20),
      child: Container(
        height: 1,
        decoration: BoxDecoration(
          gradient: LinearGradient(
            colors: [mid.withValues(alpha: 0), mid, mid.withValues(alpha: 0)],
          ),
        ),
      ),
    );
  }
}
