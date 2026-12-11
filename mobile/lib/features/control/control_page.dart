import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/utils/command_id.dart';
import '../../models/enums.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../dashboard/dashboard_provider.dart';
import '../realtime/realtime_providers.dart';
import '../schedules/schedules_page.dart';

/// Kontrol — aksi feeder & pergantian air (POST sesuai api.rs).
class ControlPage extends ConsumerStatefulWidget {
  const ControlPage({super.key});

  @override
  ConsumerState<ControlPage> createState() => _ControlPageState();
}

class _ControlPageState extends ConsumerState<ControlPage> {
  bool _busy = false;

  void _snack(String message, {bool error = false}) {
    if (!mounted) return;
    ScaffoldMessenger.of(context)
      ..clearSnackBars()
      ..showSnackBar(
        SnackBar(
          content: Text(message),
          backgroundColor: error ? const Color(0xCCB91C1C) : null,
        ),
      );
  }

  Future<bool> _confirm(String title, String body, String action) async {
    final result = await showDialog<bool>(
      context: context,
      builder: (ctx) => Dialog(
        backgroundColor: Colors.transparent,
        child: GlassCard(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(title, style: Theme.of(ctx).textTheme.titleLarge),
              const SizedBox(height: 8),
              Text(body, style: Theme.of(ctx).textTheme.bodySmall),
              const SizedBox(height: 20),
              Row(
                mainAxisAlignment: MainAxisAlignment.end,
                children: [
                  AppButton(
                    label: 'Batal',
                    variant: AppButtonVariant.ghost,
                    onPressed: () => Navigator.of(ctx).pop(false),
                  ),
                  const SizedBox(width: 8),
                  AppButton(
                    label: action,
                    variant: AppButtonVariant.primary,
                    onPressed: () => Navigator.of(ctx).pop(true),
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
    return result ?? false;
  }

  Future<void> _manualFeed() async {
    if (_busy) return;
    final settings = ref.read(dashboardProvider).valueOrNull?.settings;
    final confirmed = await _confirm(
      'Beri pakan sekarang?',
      'Feeder akan menyendok pakan '
          '${settings?.defaultFeedingGrams.toStringAsFixed(1) ?? '2'} g '
          '(${settings?.defaultFeedingPortion ?? 'medium'}).',
      'Kirim',
    );
    if (!confirmed) return;

    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .manualFeed(
            commandId: newCommandId(),
            portionSize: settings?.defaultFeedingPortion ?? 'medium',
            portionGrams: settings?.defaultFeedingGrams ?? 2,
          );
      _snack(res.message);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _startWaterChange() async {
    if (_busy) return;
    final settings = ref.read(dashboardProvider).valueOrNull?.settings;
    final confirmed = await _confirm(
      'Mulai pergantian air?',
      'Pompa kuras akan menyala, lalu diisi kembali hingga '
          '${settings?.waterChangePercent.toStringAsFixed(0) ?? '30'}% air '
          'diganti. Proses bisa dihentikan kapan saja.',
      'Mulai',
    );
    if (!confirmed) return;

    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .startWaterChange(
            commandId: newCommandId(),
            targetChangePercent: settings?.waterChangePercent,
          );
      _snack(res.message);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _stopWaterChange() async {
    if (_busy) return;
    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .stopWaterChange(reason: 'Dihentikan pengguna');
      _snack(res.message);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _toggleFeedingAuto() async {
    final feeding = ref.read(feedingProvider);
    if (feeding == null || _busy) return;
    setState(() => _busy = true);
    try {
      final updated = await ref
          .read(aquasenseApiProvider)
          .toggleFeedingAuto(!feeding.autoEnabled);
      ref.read(feedingProvider.notifier).state = updated;
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _toggleWaterAuto() async {
    final wc = ref.read(waterChangeProvider);
    if (wc == null || _busy) return;
    setState(() => _busy = true);
    try {
      final updated = await ref
          .read(aquasenseApiProvider)
          .toggleWaterChangeAuto(!wc.autoEnabled);
      ref.read(waterChangeProvider.notifier).state = updated;
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final feeding = ref.watch(feedingProvider);
    final wc = ref.watch(waterChangeProvider);

    if (feeding == null && wc == null) {
      return const Center(child: CircularProgressIndicator());
    }

    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 96),
      children: [
        Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            Text('Kontrol', style: theme.textTheme.headlineSmall),
            AppButton(
              label: 'Jadwal',
              icon: Icons.calendar_month_outlined,
              variant: AppButtonVariant.ghost,
              small: true,
              onPressed: () => Navigator.of(context).push(
                MaterialPageRoute<void>(
                  builder: (_) => const SchedulesPage(embedded: false),
                ),
              ),
            ),
          ],
        ),
        const SizedBox(height: 16),

        // ── Pemberian pakan ──
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Pemberian Pakan', style: theme.textTheme.titleMedium),
                  StatusBadge(
                    label: switch (feeding?.runState) {
                      FeedingRunState.feeding => 'BERJALAN',
                      FeedingRunState.completed => 'SELESAI',
                      FeedingRunState.failed => 'GAGAL',
                      _ => 'SIAP',
                    },
                    tone: switch (feeding?.runState) {
                      FeedingRunState.feeding => StatusTone.info,
                      FeedingRunState.completed => StatusTone.success,
                      FeedingRunState.failed => StatusTone.danger,
                      _ => StatusTone.success,
                    },
                  ),
                ],
              ),
              const SizedBox(height: 6),
              Text(
                feeding == null
                    ? 'Memuat status…'
                    : 'Hari ini ${feeding.todayCount}/${feeding.maxPerDay} '
                          'kali • cooldown '
                          '${feeding.cooldownRemainingSecs}s'
                          '${feeding.isSimulated ? ' • simulasi' : ''}',
                style: theme.textTheme.bodySmall,
              ),
              const SizedBox(height: 12),
              SwitchListTile(
                value: feeding?.autoEnabled ?? false,
                onChanged: _busy ? null : (_) => _toggleFeedingAuto(),
                contentPadding: EdgeInsets.zero,
                title: const Text('Pakan otomatis'),
                subtitle: Text(
                  'Ikuti jadwal harian',
                  style: theme.textTheme.bodySmall,
                ),
              ),
              const SizedBox(height: 8),
              AppButton(
                label: 'Beri Pakan Sekarang',
                icon: Icons.pets_outlined,
                variant: AppButtonVariant.primary,
                expand: true,
                onPressed: _busy || feeding?.runState == FeedingRunState.feeding
                    ? null
                    : _manualFeed,
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),

        // ── Pergantian air ──
        GlassCard(
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Ganti Air', style: theme.textTheme.titleMedium),
                  StatusBadge(
                    label: wc?.state.label ?? 'Siaga (IDLE)',
                    tone: switch (wc?.state) {
                      null => StatusTone.neutral,
                      WaterChangeState.completed => StatusTone.success,
                      WaterChangeState.failed => StatusTone.danger,
                      WaterChangeState.stopped => StatusTone.warning,
                      _ when wc!.state.isActive => StatusTone.info,
                      _ => StatusTone.neutral,
                    },
                  ),
                ],
              ),
              const SizedBox(height: 8),
              if (wc != null) ...[
                ClipRRect(
                  borderRadius: BorderRadius.circular(999),
                  child: LinearProgressIndicator(
                    value: (wc.progressPercent / 100).clamp(0.0, 1.0),
                    minHeight: 8,
                    backgroundColor: theme.colorScheme.surfaceContainerHighest,
                  ),
                ),
                const SizedBox(height: 8),
                Text(
                  '${wc.state.label} • level '
                  '${wc.currentWaterLevel.toStringAsFixed(0)}%'
                  ' → target ${wc.targetWaterLevel.toStringAsFixed(0)}%'
                  '${wc.isSimulated ? ' • simulasi' : ''}',
                  style: theme.textTheme.bodySmall,
                ),
                if (wc.drainPumpActive || wc.fillPumpActive) ...[
                  const SizedBox(height: 6),
                  Row(
                    children: [
                      if (wc.drainPumpActive)
                        const StatusBadge(
                          label: 'POMPA KURAS',
                          tone: StatusTone.info,
                        ),
                      if (wc.drainPumpActive && wc.fillPumpActive)
                        const SizedBox(width: 8),
                      if (wc.fillPumpActive)
                        const StatusBadge(
                          label: 'POMPA ISI',
                          tone: StatusTone.info,
                        ),
                    ],
                  ),
                ],
              ],
              const SizedBox(height: 12),
              SwitchListTile(
                value: wc?.autoEnabled ?? false,
                onChanged: _busy ? null : (_) => _toggleWaterAuto(),
                contentPadding: EdgeInsets.zero,
                title: const Text('Ganti air otomatis'),
                subtitle: Text(
                  'Ikuti jadwal harian',
                  style: theme.textTheme.bodySmall,
                ),
              ),
              const SizedBox(height: 8),
              if (wc != null && wc.state.isActive)
                AppButton(
                  label: 'Hentikan Sekarang',
                  icon: Icons.stop_circle_outlined,
                  variant: AppButtonVariant.danger,
                  expand: true,
                  onPressed: _busy ? null : _stopWaterChange,
                )
              else
                AppButton(
                  label: 'Mulai Ganti Air',
                  icon: Icons.waves_outlined,
                  variant: AppButtonVariant.primary,
                  expand: true,
                  onPressed: _busy ? null : _startWaterChange,
                ),
            ],
          ),
        ),
      ],
    );
  }
}
