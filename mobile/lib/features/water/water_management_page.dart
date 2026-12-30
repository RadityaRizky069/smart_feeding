import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../core/utils/command_id.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/enums.dart';
import '../../models/water_change.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/liquid_switch.dart';
import '../../shared/widgets/status_badge.dart';
import '../aquarium/aquarium_canvas.dart';
import '../dashboard/dashboard_provider.dart';
import '../realtime/realtime_providers.dart';

/// Automatic Water Change System — port 1:1 dari
/// `frontend/src/pages/water_management.rs` lengkap dengan safety banner,
/// animasi akuarium level air live, stepper 5-tahap, tombol STOP darurat,
/// dan riwayat pergantian air.
class WaterManagementPage extends ConsumerStatefulWidget {
  const WaterManagementPage({super.key});

  @override
  ConsumerState<WaterManagementPage> createState() =>
      _WaterManagementPageState();
}

class _WaterManagementPageState extends ConsumerState<WaterManagementPage> {
  final _changePctCtrl = TextEditingController(text: '20');
  final _targetLvlCtrl = TextEditingController(text: '88');
  bool _syncedDefaults = false;
  bool _busy = false;

  @override
  void dispose() {
    _changePctCtrl.dispose();
    _targetLvlCtrl.dispose();
    super.dispose();
  }

  void _toast(ToastKind kind, String title, String body) {
    ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  Future<void> _toggleAuto() async {
    final wc = ref.read(waterChangeProvider);
    if (wc == null || _busy) return;
    setState(() => _busy = true);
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
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _startProcess() async {
    if (_busy) return;
    final pct = double.tryParse(_changePctCtrl.text.trim()) ?? 20.0;
    final targetLvl = double.tryParse(_targetLvlCtrl.text.trim()) ?? 88.0;

    final ok = await showDialog<bool>(
      context: context,
      builder: (ctx) => Dialog(
        backgroundColor: Colors.transparent,
        child: GlassCard(
          variant: GlassVariant.smoke,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                'Mulai Pergantian Air?',
                style: Theme.of(ctx).textTheme.titleLarge,
              ),
              const SizedBox(height: 8),
              Text(
                'Sistem akan menjalankan PRE_CHECK keselamatan, menguras '
                '${pct.toStringAsFixed(0)}% air, lalu mengisi kembali ke target '
                '${targetLvl.toStringAsFixed(0)}%. Tombol STOP selalu tersedia.',
                style: Theme.of(ctx).textTheme.bodySmall,
              ),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  AppButton(
                    label: 'Batal',
                    variant: AppButtonVariant.ghost,
                    small: true,
                    onPressed: () => Navigator.of(ctx).pop(false),
                  ),
                  const SizedBox(width: 8),
                  AppButton(
                    label: 'Mulai',
                    variant: AppButtonVariant.primary,
                    small: true,
                    onPressed: () => Navigator.of(ctx).pop(true),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
    if (ok != true) return;

    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .startWaterChange(
            commandId: newCommandId(),
            targetChangePercent: pct,
            targetLevel: targetLvl,
          );
      _toast(
        ToastKind.success,
        res.isSimulated ? 'Pergantian Air (Simulasi)' : 'Pergantian Air',
        res.message,
      );
      ref.invalidate(dashboardProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Memulai Proses', e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _stopProcess() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .stopWaterChange(reason: 'Dihentikan pengguna dari aplikasi mobile');
      _toast(ToastKind.warning, 'Proses Dihentikan', res.message);
      ref.invalidate(dashboardProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Menghentikan Proses', e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  int _stateRank(WaterChangeState s) => switch (s) {
    WaterChangeState.preCheck => 1,
    WaterChangeState.draining => 2,
    WaterChangeState.filling => 3,
    WaterChangeState.verifying => 4,
    WaterChangeState.completed => 5,
    _ => 0,
  };

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final wc = ref.watch(waterChangeProvider);
    final sensor = ref.watch(latestSensorProvider);
    final objects = ref.watch(aquascapeObjectsProvider);
    final reduceMotion = ref.watch(reduceMotionProvider);

    if (ref.watch(deviceProvider)?.hasDrainPump != true) {
      return ListView(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 108),
        children: [
          Text('Level Air', style: theme.textTheme.headlineSmall),
          const SizedBox(height: 16),
          GlassCard(
            padding: const EdgeInsets.all(20),
            variant: GlassVariant.frosted,
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(sensor == null ? 'Menunggu ESP32' : '${sensor.waterLevel.toStringAsFixed(1)}%',
                    style: theme.textTheme.headlineMedium),
                const SizedBox(height: 12),
                const Text('ThingSpeak · Field 4. Channel ini tidak mendukung kontrol pompa.'),
              ],
            ),
          ),
        ],
      );
    }
    if (wc == null) {
      return const Center(child: CircularProgressIndicator(strokeWidth: 2));
    }

    if (!_syncedDefaults) {
      _syncedDefaults = true;
      _changePctCtrl.text = wc.targetChangePercent.toStringAsFixed(0);
      _targetLvlCtrl.text = wc.targetWaterLevel.toStringAsFixed(0);
    }

    final liveWaterLevel = sensor?.waterLevel ?? wc.currentWaterLevel;
    final curRank = _stateRank(wc.state);
    final stateTone = switch (wc.state) {
      WaterChangeState.completed => StatusTone.success,
      WaterChangeState.failed => StatusTone.danger,
      WaterChangeState.stopped => StatusTone.warning,
      _ when wc.state.isActive => StatusTone.info,
      _ => StatusTone.neutral,
    };

    const steps = <(int, String)>[
      (1, '1. PRE_CHECK'),
      (2, '2. DRAINING'),
      (3, '3. FILLING'),
      (4, '4. VERIFYING'),
      (5, '5. COMPLETED'),
    ];

    return RefreshIndicator(
      onRefresh: () async => ref.invalidate(dashboardProvider),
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
                    Text('Water Management', style: theme.textTheme.headlineSmall),
                    const SizedBox(height: 4),
                    Text(
                      'State machine pergantian air otomatis dengan interlock keselamatan backend.',
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              StatusBadge(label: wc.state.label, tone: stateTone),
            ],
          ),
          const SizedBox(height: 16),

          // Safety Disclaimer Banner
          GlassCard(
            variant: GlassVariant.sheer,
            padding: const EdgeInsets.all(14),
            radius: 18,
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(
                  Icons.shield_outlined,
                  size: 19,
                  color: theme.colorScheme.onSurfaceVariant,
                ),
                const SizedBox(width: 10),
                Expanded(
                  child: Text(
                    'Catatan Keselamatan: Simulasi bukan bukti keamanan perangkat fisik. Verifikasi sensor level air, sensor kebocoran, pompa drain/fill, dan batas keselamatan sebelum dipasang pada akuarium nyata.',
                    style: theme.textTheme.labelSmall?.copyWith(height: 1.45),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),

          // Live Tank Visual + State Machine Stepper
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                ClipRRect(
                  borderRadius: BorderRadius.circular(18),
                  child: AquariumCanvas(
                    waterLevel: liveWaterLevel,
                    objects: objects,
                    compact: true,
                    reduceMotion: reduceMotion,
                  ),
                ),
                const SizedBox(height: 14),

                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Text(
                        wc.statusMessage.isNotEmpty
                            ? wc.statusMessage
                            : 'Level ${liveWaterLevel.toStringAsFixed(1)}% → Target ${wc.targetWaterLevel.toStringAsFixed(0)}%',
                        style: theme.textTheme.bodySmall,
                      ),
                    ),
                    const SizedBox(width: 8),
                    Text(
                      '${wc.progressPercent.toStringAsFixed(0)}%',
                      style: theme.textTheme.titleSmall,
                    ),
                  ],
                ),
                const SizedBox(height: 8),

                // Neutral Luminous Progress Bar
                ClipRRect(
                  borderRadius: BorderRadius.circular(999),
                  child: LinearProgressIndicator(
                    value: (wc.progressPercent / 100.0).clamp(0.0, 1.0),
                    minHeight: 6,
                  ),
                ),
                const SizedBox(height: 12),

                // 5-Step Pipeline Stepper
                Wrap(
                  spacing: 6,
                  runSpacing: 6,
                  children: [
                    for (final step in steps)
                      _StepPill(
                        label: step.$2,
                        active: curRank == step.$1 && wc.state.isActive,
                        done:
                            curRank > step.$1 ||
                            (step.$1 == 5 &&
                                wc.state == WaterChangeState.completed),
                        isDark: isDark,
                      ),
                  ],
                ),

                if (wc.drainPumpActive || wc.fillPumpActive) ...[
                  const SizedBox(height: 12),
                  Wrap(
                    spacing: 8,
                    children: [
                      if (wc.drainPumpActive)
                        const StatusBadge(
                          label: 'POMPA KURAS AKTIF',
                          tone: StatusTone.warning,
                        ),
                      if (wc.fillPumpActive)
                        const StatusBadge(
                          label: 'POMPA ISI AKTIF',
                          tone: StatusTone.success,
                        ),
                    ],
                  ),
                ],
              ],
            ),
          ),
          const SizedBox(height: 16),

          // Control Panel
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          'Pergantian Air Otomatis',
                          style: theme.textTheme.titleMedium,
                        ),
                        const SizedBox(height: 2),
                        Text(
                          'Batas aman ${wc.safetyMinLevel.toStringAsFixed(0)}%–${wc.safetyMaxLevel.toStringAsFixed(0)}%'
                          '${wc.isSimulated ? ' • Simulasi' : ''}',
                          style: theme.textTheme.labelSmall,
                        ),
                      ],
                    ),
                    LiquidSwitch(
                      value: wc.autoEnabled,
                      semanticLabel: 'Aktifkan pergantian air otomatis',
                      onChanged: _busy ? null : (_) => _toggleAuto(),
                    ),
                  ],
                ),
                const SizedBox(height: 16),

                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _changePctCtrl,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(
                          labelText: 'Persentase Ganti (%)',
                        ),
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: TextField(
                        controller: _targetLvlCtrl,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(
                          labelText: 'Target Level (%)',
                        ),
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 16),

                if (wc.state.isActive)
                  AppButton(
                    label: 'Hentikan Proses (STOP)',
                    icon: Icons.stop_circle_outlined,
                    variant: AppButtonVariant.danger,
                    expand: true,
                    onPressed: _busy ? null : _stopProcess,
                  )
                else
                  AppButton(
                    label: 'Mulai Pergantian Air',
                    icon: Icons.play_arrow_rounded,
                    variant: AppButtonVariant.primary,
                    expand: true,
                    onPressed: _busy ? null : _startProcess,
                  ),
                const SizedBox(height: 10),
                AppButton(
                  label: 'Kelola Jadwal Pergantian Air',
                  icon: Icons.calendar_month_outlined,
                  variant: AppButtonVariant.normal,
                  small: true,
                  expand: true,
                  onPressed: () =>
                      ref.read(shellNavIndexProvider.notifier).state = 4,
                ),
              ],
            ),
          ),
          const SizedBox(height: 18),

          // Riwayat Pergantian Air
          Text('Riwayat Pergantian Air', style: theme.textTheme.titleMedium),
          const SizedBox(height: 10),
          if (wc.recentLogs.isEmpty)
            GlassCard(
              variant: GlassVariant.sheer,
              padding: const EdgeInsets.all(18),
              child: Text(
                'Belum ada riwayat pergantian air.',
                style: theme.textTheme.bodySmall,
              ),
            )
          else
            for (final log in wc.recentLogs) ...[
              _WaterLogCard(log: log),
              const SizedBox(height: 10),
            ],
        ],
      ),
    );
  }
}

class _StepPill extends StatelessWidget {
  const _StepPill({
    required this.label,
    required this.active,
    required this.done,
    required this.isDark,
  });

  final String label;
  final bool active;
  final bool done;
  final bool isDark;

  @override
  Widget build(BuildContext context) {
    final success = statusColor(context, StatusTone.success);
    final bg = done
        ? success.withValues(alpha: 0.10)
        : active
        ? (isDark ? const Color(0x1FFFFFFF) : const Color(0x18121418))
        : (isDark ? const Color(0x08FFFFFF) : const Color(0x45FFFFFF));
    final border = done
        ? success.withValues(alpha: 0.28)
        : active
        ? (isDark ? const Color(0x4DFFFFFF) : const Color(0x42121418))
        : (isDark ? const Color(0x14FFFFFF) : const Color(0x14121418));
    final fg = done
        ? success
        : active
        ? (isDark ? Colors.white : const Color(0xFF121418))
        : (isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight);

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
      decoration: BoxDecoration(
        color: bg,
        borderRadius: BorderRadius.circular(11),
        border: Border.all(color: border),
      ),
      child: Text(
        label,
        style: TextStyle(fontSize: 11.4, fontWeight: FontWeight.w500, color: fg),
      ),
    );
  }
}

class _WaterLogCard extends StatelessWidget {
  const _WaterLogCard({required this.log});

  final WaterChangeLog log;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final tone = switch (log.state) {
      WaterChangeState.completed => StatusTone.success,
      WaterChangeState.failed => StatusTone.danger,
      WaterChangeState.stopped => StatusTone.warning,
      _ => StatusTone.neutral,
    };

    return GlassCard(
      variant: GlassVariant.sheer,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      radius: 18,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  '${log.initialLevel.toStringAsFixed(0)}% → ${(log.finalLevel ?? log.targetLevel).toStringAsFixed(0)}% '
                  '(Target ${log.targetChangePercent.toStringAsFixed(0)}%)',
                  style: theme.textTheme.titleSmall,
                ),
              ),
              StatusBadge(label: log.state.label, tone: tone, dot: true),
            ],
          ),
          const SizedBox(height: 4),
          Text(
            [
              fmtDateTime(log.startedAt),
              if (log.durationSecs != null) '${log.durationSecs} detik',
              log.source,
              if (log.isSimulated) 'Simulasi',
            ].join(' • '),
            style: theme.textTheme.labelSmall,
          ),
          if (log.failureReason != null && log.failureReason!.isNotEmpty) ...[
            const SizedBox(height: 4),
            Text(
              log.failureReason!,
              style: theme.textTheme.bodySmall?.copyWith(
                color: statusColor(context, StatusTone.danger),
              ),
            ),
          ],
        ],
      ),
    );
  }
}
