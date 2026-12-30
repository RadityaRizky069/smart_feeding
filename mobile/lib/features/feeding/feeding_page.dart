import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../core/utils/command_id.dart';
import '../../core/utils/time_fmt.dart';
import '../../models/enums.dart';
import '../../models/feeding.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/liquid_switch.dart';
import '../../shared/widgets/status_badge.dart';
import '../dashboard/dashboard_provider.dart';
import '../realtime/realtime_providers.dart';

/// Automatic Feeding System — port 1:1 dari `frontend/src/pages/feeding.rs`.
class FeedingPage extends ConsumerStatefulWidget {
  const FeedingPage({super.key});

  @override
  ConsumerState<FeedingPage> createState() => _FeedingPageState();
}

class _FeedingPageState extends ConsumerState<FeedingPage> {
  String _portionSize = 'sedang';
  late final TextEditingController _gramsCtrl = TextEditingController(
    text: '3.5',
  );
  bool _busy = false;

  static const _presets = <(String, String, double)>[
    ('kecil', 'Kecil (2.0 g)', 2.0),
    ('sedang', 'Sedang (3.5 g)', 3.5),
    ('besar', 'Besar (5.0 g)', 5.0),
  ];

  @override
  void dispose() {
    _gramsCtrl.dispose();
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
    final feeding = ref.read(feedingProvider);
    if (feeding == null || _busy) return;
    setState(() => _busy = true);
    try {
      final next = !feeding.autoEnabled;
      final updated = await ref
          .read(aquasenseApiProvider)
          .toggleFeedingAuto(next);
      ref.read(feedingProvider.notifier).state = updated;
      _toast(
        ToastKind.success,
        'Automatic Feeding',
        next ? 'Otomatisasi pakan diaktifkan.' : 'Otomatisasi pakan dinonaktifkan.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Mengubah Status', e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _confirmAndFeedNow() async {
    if (_busy) return;
    final grams = double.tryParse(_gramsCtrl.text.trim()) ?? 3.5;
    if (grams <= 0 || grams > 50) {
      _toast(
        ToastKind.warning,
        'Porsi Tidak Valid',
        'Masukkan berat pakan antara 0.5 hingga 50 gram.',
      );
      return;
    }

    final confirmed = await showDialog<bool>(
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
                'Konfirmasi Pemberian Pakan',
                style: Theme.of(ctx).textTheme.titleLarge,
              ),
              const SizedBox(height: 8),
              Text(
                ref.read(deviceProvider)?.mode == DeviceMode.thingspeak
                    ? 'Kirim perintah servo 90° melalui ThingSpeak? Semua porsi memakai sudut yang sama. Berat aktual bergantung pada kalibrasi servo.'
                    : 'Perintah pemberian pakan porsi $_portionSize '
                '(${grams.toStringAsFixed(1)} gram) akan segera dikirim ke '
                'sistem feeder. Lanjutkan?',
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
                    label: 'Kirim Perintah',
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
    if (confirmed != true) return;

    setState(() => _busy = true);
    try {
      final res = await ref
          .read(aquasenseApiProvider)
          .manualFeed(
            commandId: newCommandId(),
            portionSize: _portionSize,
            portionGrams: grams,
          );
      _toast(
        ToastKind.success,
        res.isSimulated ? 'Feed Now (Simulasi)' : 'Feed Now',
        res.message,
      );
      ref.invalidate(dashboardProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Pemberian Pakan Gagal', e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final feeding = ref.watch(feedingProvider);

    if (feeding == null) {
      return const Center(child: CircularProgressIndicator(strokeWidth: 2));
    }

    final isFeeding = feeding.runState == FeedingRunState.feeding;
    final statusBadge = switch (feeding.runState) {
      FeedingRunState.feeding => ('FEEDING', StatusTone.info),
      FeedingRunState.completed => ('SELESAI', StatusTone.success),
      FeedingRunState.failed => ('GAGAL', StatusTone.danger),
      FeedingRunState.idle => ('SIAP', StatusTone.success),
    };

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
                    Text(
                      'Automatic Feeding',
                      style: theme.textTheme.headlineSmall,
                    ),
                    const SizedBox(height: 4),
                    Text(
                      'Kontrol pemberian pakan manual & terjadwal dengan pengaman batas harian.',
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              StatusBadge(label: statusBadge.$1, tone: statusBadge.$2),
            ],
          ),
          const SizedBox(height: 18),

          // Ringkasan Status Feeding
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
                          'Pemberian Pakan Otomatis',
                          style: theme.textTheme.titleMedium,
                        ),
                        const SizedBox(height: 2),
                        Text(
                          feeding.isSimulated
                              ? 'Mode Simulasi • Feeder ${feeding.feederDeviceStatus}'
                              : 'Feeder ${feeding.feederDeviceStatus}',
                          style: theme.textTheme.bodySmall,
                        ),
                      ],
                    ),
                    LiquidSwitch(
                      value: feeding.autoEnabled,
                      semanticLabel: 'Aktifkan pakan otomatis',
                      onChanged: _busy ? null : (_) => _toggleAuto(),
                    ),
                  ],
                ),
                const Divider(height: 26),
                Row(
                  children: [
                    Expanded(
                      child: _MiniStat(
                        label: 'Hari Ini',
                        value: '${feeding.todayCount}/${feeding.maxPerDay}',
                      ),
                    ),
                    Expanded(
                      child: _MiniStat(
                        label: 'Jadwal Berikutnya',
                        value: feeding.nextSchedule?.timeHhmm ?? '—',
                      ),
                    ),
                    Expanded(
                      child: _MiniStat(
                        label: 'Cooldown',
                        value: feeding.cooldownRemainingSecs > 0
                            ? '${feeding.cooldownRemainingSecs}d'
                            : 'Siap',
                      ),
                    ),
                  ],
                ),
                if (feeding.lastFeeding?.executedAt != null) ...[
                  const SizedBox(height: 12),
                  Text(
                    'Terakhir: ${fmtDateTime(feeding.lastFeeding!.executedAt!)} '
                    '(${feeding.lastFeeding!.portionGrams.toStringAsFixed(1)} g • ${feeding.lastFeeding!.source})',
                    style: theme.textTheme.labelSmall,
                  ),
                ],
              ],
            ),
          ),
          const SizedBox(height: 16),

          // Feed Now Control Card
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Feed Now', style: theme.textTheme.titleMedium),
                    if (feeding.isSimulated)
                      const StatusBadge(
                        label: 'SIMULASI',
                        tone: StatusTone.neutral,
                        dot: false,
                      ),
                  ],
                ),
                const SizedBox(height: 14),

                // Pilihan Porsi
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    for (final p in _presets)
                      GestureDetector(
                        onTap: () => setState(() {
                          _portionSize = p.$1;
                          _gramsCtrl.text = p.$3.toStringAsFixed(1);
                        }),
                        child: AnimatedContainer(
                          duration: AppTokens.durationIn,
                          curve: AppTokens.easeFluid,
                          padding: const EdgeInsets.symmetric(
                            horizontal: 13,
                            vertical: 8,
                          ),
                          decoration: BoxDecoration(
                            color: _portionSize == p.$1
                                ? (isDark
                                      ? const Color(0x2BFFFFFF)
                                      : const Color(0xEB121418))
                                : (isDark
                                      ? const Color(0x0CFFFFFF)
                                      : const Color(0x55FFFFFF)),
                            borderRadius: BorderRadius.circular(
                              AppTokens.radiusPill,
                            ),
                            border: Border.all(
                              color: _portionSize == p.$1
                                  ? (isDark
                                        ? const Color(0x47FFFFFF)
                                        : const Color(0xEB121418))
                                  : (isDark
                                        ? const Color(0x16FFFFFF)
                                        : const Color(0x1E121418)),
                            ),
                          ),
                          child: Text(
                            p.$2,
                            style: TextStyle(
                              fontSize: 12.6,
                              fontWeight: FontWeight.w500,
                              color: _portionSize == p.$1
                                  ? Colors.white
                                  : theme.colorScheme.onSurfaceVariant,
                            ),
                          ),
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: 14),

                TextField(
                  controller: _gramsCtrl,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: const InputDecoration(
                    labelText: 'Jumlah Porsi (gram)',
                    hintText: '3.5',
                  ),
                ),

                if (isFeeding) ...[
                  const SizedBox(height: 14),
                  Container(
                    padding: const EdgeInsets.all(12),
                    decoration: BoxDecoration(
                      color: isDark
                          ? const Color(0x12FFFFFF)
                          : const Color(0x66FFFFFF),
                      borderRadius: BorderRadius.circular(14),
                      border: Border.all(
                        color: isDark
                            ? const Color(0x22FFFFFF)
                            : const Color(0x1E121418),
                      ),
                    ),
                    child: Row(
                      children: [
                        const SizedBox(
                          width: 18,
                          height: 18,
                          child: CircularProgressIndicator(strokeWidth: 2),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Text(
                            feeding.isSimulated
                                ? 'Feeder sedang menabur pakan (Simulasi)…'
                                : 'Feeder sedang menjalankan perintah pakan…',
                            style: theme.textTheme.bodySmall,
                          ),
                        ),
                      ],
                    ),
                  ),
                ],

                const SizedBox(height: 16),
                Row(
                  children: [
                    Expanded(
                      child: AppButton(
                        label: isFeeding
                            ? 'Sedang Memberi Pakan…'
                            : 'Feed Now',
                        icon: Icons.set_meal_outlined,
                        variant: AppButtonVariant.primary,
                        expand: true,
                        onPressed: (_busy || isFeeding)
                            ? null
                            : _confirmAndFeedNow,
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                AppButton(
                  label: 'Kelola Jadwal Pakan',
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

          // Riwayat Pemberian Pakan
          Text('Riwayat Pemberian Pakan', style: theme.textTheme.titleMedium),
          const SizedBox(height: 10),
          if (feeding.recentLogs.isEmpty)
            GlassCard(
              variant: GlassVariant.sheer,
              padding: const EdgeInsets.all(18),
              child: Text(
                'Belum ada riwayat pemberian pakan.',
                style: theme.textTheme.bodySmall,
              ),
            )
          else
            for (final log in feeding.recentLogs) ...[
              _FeedingLogCard(log: log),
              const SizedBox(height: 10),
            ],
        ],
      ),
    );
  }
}

class _MiniStat extends StatelessWidget {
  const _MiniStat({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(label, style: theme.textTheme.labelSmall),
        const SizedBox(height: 4),
        Text(value, style: theme.textTheme.titleLarge),
      ],
    );
  }
}

class _FeedingLogCard extends StatelessWidget {
  const _FeedingLogCard({required this.log});

  final FeedingLog log;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final tone = switch (log.status.toLowerCase()) {
      'completed' || 'success' => StatusTone.success,
      'failed' => StatusTone.danger,
      _ => StatusTone.warning,
    };

    return GlassCard(
      variant: GlassVariant.sheer,
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
      radius: 18,
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  '${log.portionGrams.toStringAsFixed(1)} g (${log.portionSize})',
                  style: theme.textTheme.titleSmall,
                ),
                const SizedBox(height: 3),
                Text(
                  [
                    if (log.executedAt != null) fmtDateTime(log.executedAt!),
                    log.source,
                    if (log.isSimulated) 'Simulasi',
                  ].join(' • '),
                  style: theme.textTheme.labelSmall,
                ),
              ],
            ),
          ),
          StatusBadge(label: log.status.toUpperCase(), tone: tone, dot: true),
        ],
      ),
    );
  }
}
