import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/config/app_config.dart';
import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/storage/session_store.dart';
import '../../core/theme/app_tokens.dart';
import '../../models/device.dart';
import '../../models/enums.dart';
import '../../models/settings.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/liquid_switch.dart';
import '../../shared/widgets/status_badge.dart';
import '../auth/auth_controller.dart';
import '../dashboard/dashboard_provider.dart';
import '../history/logs_provider.dart';
import '../notifications/notifications_page.dart';
import '../realtime/realtime_providers.dart';
import '../schedules/schedules_page.dart';

final devicesProvider = FutureProvider<DevicesResponse>(
  (ref) => ref.read(aquasenseApiProvider).devices(),
);

/// Settings & Device Management — port 1:1 dari `settings.rs` & `devices.rs`
/// di web + konfigurasi Base URL server Android.
class SettingsPage extends ConsumerStatefulWidget {
  const SettingsPage({super.key});

  @override
  ConsumerState<SettingsPage> createState() => _SettingsPageState();
}

class _SettingsPageState extends ConsumerState<SettingsPage> {
  final _nameCtrl = TextEditingController();
  final _descCtrl = TextEditingController();
  final _fishCtrl = TextEditingController();
  final _tempMinCtrl = TextEditingController();
  final _tempMaxCtrl = TextEditingController();
  final _phMinCtrl = TextEditingController();
  final _phMaxCtrl = TextEditingController();
  final _wlMinCtrl = TextEditingController();
  final _wlMaxCtrl = TextEditingController();
  final _feedGramsCtrl = TextEditingController();
  final _feedMaxCtrl = TextEditingController();
  final _feedCooldownCtrl = TextEditingController();
  final _wcTargetCtrl = TextEditingController();
  final _wcPctCtrl = TextEditingController();
  final _wcSafeMinCtrl = TextEditingController();
  final _wcSafeMaxCtrl = TextEditingController();

  bool _hydrated = false;
  bool _savingSettings = false;
  bool _busyDevice = false;
  Future<void> _appearanceSync = Future.value();

  @override
  void dispose() {
    for (final c in [
      _nameCtrl,
      _descCtrl,
      _fishCtrl,
      _tempMinCtrl,
      _tempMaxCtrl,
      _phMinCtrl,
      _phMaxCtrl,
      _wlMinCtrl,
      _wlMaxCtrl,
      _feedGramsCtrl,
      _feedMaxCtrl,
      _feedCooldownCtrl,
      _wcTargetCtrl,
      _wcPctCtrl,
      _wcSafeMinCtrl,
      _wcSafeMaxCtrl,
    ]) {
      c.dispose();
    }
    super.dispose();
  }

  void _hydrateFrom(SystemSettings s) {
    _hydrated = true;
    _nameCtrl.text = s.aquariumName;
    _descCtrl.text = s.aquariumDescription;
    _fishCtrl.text = '${s.fishCount}';
    _tempMinCtrl.text = s.tempMin.toStringAsFixed(1);
    _tempMaxCtrl.text = s.tempMax.toStringAsFixed(1);
    _phMinCtrl.text = s.phMin.toStringAsFixed(1);
    _phMaxCtrl.text = s.phMax.toStringAsFixed(1);
    _wlMinCtrl.text = s.waterLevelMin.toStringAsFixed(0);
    _wlMaxCtrl.text = s.waterLevelMax.toStringAsFixed(0);
    _feedGramsCtrl.text = s.defaultFeedingGrams.toStringAsFixed(1);
    _feedMaxCtrl.text = '${s.maxFeedingsPerDay}';
    _feedCooldownCtrl.text = '${s.feedingCooldownSecs}';
    _wcTargetCtrl.text = s.waterTargetLevel.toStringAsFixed(0);
    _wcPctCtrl.text = s.waterChangePercent.toStringAsFixed(0);
    _wcSafeMinCtrl.text = s.waterSafetyMin.toStringAsFixed(0);
    _wcSafeMaxCtrl.text = s.waterSafetyMax.toStringAsFixed(0);
  }

  void _toast(ToastKind kind, String title, String body) {
    ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  Future<void> _setTheme(bool light) async {
    final mode = light ? ThemeMode.light : ThemeMode.dark;
    ref.read(themeModeProvider.notifier).state = mode;
    await ref.read(sessionStoreProvider).saveTheme(light ? 'light' : 'dark');
    await _syncAppearance();
  }

  Future<void> _setReduceMotion(bool reduce) async {
    ref.read(reduceMotionProvider.notifier).state = reduce;
    await ref.read(sessionStoreProvider).saveReduceMotion(reduce);
    await _syncAppearance();
  }

  /// Simpan preferensi tampilan ke backend (`PUT /api/settings`) secara
  /// berurutan agar dua perubahan cepat tidak saling menimpa.
  Future<void> _syncAppearance() {
    final next = _appearanceSync.then((_) async {
      var base =
          ref.read(settingsProvider) ??
          ref.read(dashboardProvider).valueOrNull?.settings;

      final isLight = ref.read(themeModeProvider) == ThemeMode.light;
      final reduceMotion = ref.read(reduceMotionProvider);
      try {
        base ??= await ref.read(aquasenseApiProvider).settings();
        if (!mounted) return;
        final saved = await ref
            .read(aquasenseApiProvider)
            .updateSettings(
              base.copyWith(
                theme: isLight ? 'light' : 'dark',
                reduceMotion: reduceMotion,
              ),
            );
        if (!mounted) return;
        ref.read(settingsProvider.notifier).state = saved;
      } on ApiFailure catch (e) {
        if (!mounted) return;
        _toast(ToastKind.danger, 'Gagal Menyinkronkan Tampilan', e.message);
      }
    });
    _appearanceSync = next.then<void>((_) {}, onError: (_) {});
    return next;
  }

  Future<void> _saveSettings(SystemSettings base) async {
    if (_savingSettings) return;
    setState(() => _savingSettings = true);
    try {
      final isLight = ref.read(themeModeProvider) == ThemeMode.light;
      final reduceMotion = ref.read(reduceMotionProvider);
      final updated = base.copyWith(
        aquariumName: _nameCtrl.text.trim().isNotEmpty
            ? _nameCtrl.text.trim()
            : base.aquariumName,
        aquariumDescription: _descCtrl.text.trim(),
        fishCount: int.tryParse(_fishCtrl.text.trim()) ?? base.fishCount,
        tempMin: double.tryParse(_tempMinCtrl.text.trim()) ?? base.tempMin,
        tempMax: double.tryParse(_tempMaxCtrl.text.trim()) ?? base.tempMax,
        phMin: double.tryParse(_phMinCtrl.text.trim()) ?? base.phMin,
        phMax: double.tryParse(_phMaxCtrl.text.trim()) ?? base.phMax,
        waterLevelMin:
            double.tryParse(_wlMinCtrl.text.trim()) ?? base.waterLevelMin,
        waterLevelMax:
            double.tryParse(_wlMaxCtrl.text.trim()) ?? base.waterLevelMax,
        defaultFeedingGrams:
            double.tryParse(_feedGramsCtrl.text.trim()) ??
            base.defaultFeedingGrams,
        maxFeedingsPerDay:
            int.tryParse(_feedMaxCtrl.text.trim()) ?? base.maxFeedingsPerDay,
        feedingCooldownSecs:
            int.tryParse(_feedCooldownCtrl.text.trim()) ??
            base.feedingCooldownSecs,
        waterTargetLevel:
            double.tryParse(_wcTargetCtrl.text.trim()) ?? base.waterTargetLevel,
        waterChangePercent:
            double.tryParse(_wcPctCtrl.text.trim()) ?? base.waterChangePercent,
        waterSafetyMin:
            double.tryParse(_wcSafeMinCtrl.text.trim()) ?? base.waterSafetyMin,
        waterSafetyMax:
            double.tryParse(_wcSafeMaxCtrl.text.trim()) ?? base.waterSafetyMax,
        theme: isLight ? 'light' : 'dark',
        reduceMotion: reduceMotion,
      );

      final saved = await ref
          .read(aquasenseApiProvider)
          .updateSettings(updated);
      ref.read(settingsProvider.notifier).state = saved;
      _hydrateFrom(saved);
      _toast(
        ToastKind.success,
        'Pengaturan Disimpan',
        'Konfigurasi akuarium & ambang batas berhasil diperbarui.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Menyimpan', e.message);
    } finally {
      if (mounted) setState(() => _savingSettings = false);
    }
  }

  Future<void> _testMqtt() async {
    if (_busyDevice) return;
    setState(() => _busyDevice = true);
    try {
      final res = await ref.read(aquasenseApiProvider).testMqtt();
      ref.invalidate(devicesProvider);
      _toast(
        res.verified ? ToastKind.success : ToastKind.warning,
        'Uji Koneksi MQTT',
        res.message,
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Uji MQTT Gagal', e.message);
    } finally {
      if (mounted) setState(() => _busyDevice = false);
    }
  }

  Future<void> _switchMode(DeviceMode mode) async {
    if (_busyDevice) return;
    setState(() => _busyDevice = true);
    try {
      final dev = await ref.read(aquasenseApiProvider).switchDeviceMode(mode);
      ref.read(deviceProvider.notifier).state = dev;
      ref.invalidate(devicesProvider);
      _toast(
        ToastKind.success,
        'Mode Perangkat',
        mode == DeviceMode.simulation
            ? 'Beralih ke Simulation Mode.'
            : 'Beralih ke Hardware Mode.',
      );
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Mengubah Mode', e.message);
    } finally {
      if (mounted) setState(() => _busyDevice = false);
    }
  }

  Future<void> _resetSimulator() async {
    if (_busyDevice) return;
    setState(() => _busyDevice = true);
    try {
      final res = await ref.read(aquasenseApiProvider).resetSimulator();
      ref.invalidate(dashboardProvider);
      _toast(ToastKind.success, 'Simulator', res.message);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal Reset Simulator', e.message);
    } finally {
      if (mounted) setState(() => _busyDevice = false);
    }
  }

  Future<void> _editBaseUrl(String current) async {
    final controller = TextEditingController(text: current);
    String? error;

    final newUrl = await showDialog<String>(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setModalState) {
          void submit() {
            final raw = controller.text.trim().replaceAll(RegExp(r'/+$'), '');
            final uri = Uri.tryParse(raw);
            if (uri == null ||
                !(uri.isScheme('http') || uri.isScheme('https')) ||
                uri.host.isEmpty) {
              setModalState(
                () => error = 'URL tidak valid — awali http:// atau https://',
              );
              return;
            }
            Navigator.of(ctx).pop(raw);
          }

          return Dialog(
            backgroundColor: Colors.transparent,
            child: GlassCard(
              variant: GlassVariant.smoke,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Text(
                    'Base URL Server',
                    style: Theme.of(ctx).textTheme.titleLarge,
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: controller,
                    keyboardType: TextInputType.url,
                    decoration: const InputDecoration(
                      labelText: 'Base URL',
                      hintText: 'http://10.0.2.2:8081',
                    ),
                  ),
                  if (error != null) ...[
                    const SizedBox(height: 8),
                    Text(
                      error!,
                      style: Theme.of(ctx).textTheme.bodySmall
                          ?.copyWith(color: Theme.of(ctx).colorScheme.error),
                    ),
                  ],
                  const SizedBox(height: 18),
                  Row(
                    mainAxisAlignment: MainAxisAlignment.end,
                    children: [
                      AppButton(
                        label: 'Batal',
                        variant: AppButtonVariant.ghost,
                        small: true,
                        onPressed: () => Navigator.of(ctx).pop(),
                      ),
                      const SizedBox(width: 8),
                      AppButton(
                        label: 'Simpan',
                        variant: AppButtonVariant.primary,
                        small: true,
                        onPressed: submit,
                      ),
                    ],
                  ),
                ],
              ),
            ),
          );
        },
      ),
    );
    controller.dispose();
    if (newUrl == null || newUrl == current || !mounted) return;

    await ref.read(sessionStoreProvider).saveBaseUrl(newUrl);
    ref.read(baseUrlProvider.notifier).state = newUrl;
    ref.read(aquascapeLoadedProvider.notifier).state = false;

    ref.invalidate(authStatusProvider);
    ref.invalidate(dashboardProvider);
    ref.invalidate(devicesProvider);
    ref.invalidate(logsProvider);
    ref.invalidate(feedingSchedulesProvider);
    ref.invalidate(waterSchedulesProvider);
    ref.invalidate(notificationsProvider);

    _toast(ToastKind.info, 'Server Diperbarui', 'Menyambung ulang ke $newUrl…');
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final session = ref.watch(sessionStoreProvider);
    final user = session.user;
    final baseUrl = ref.watch(baseUrlProvider);
    final themeMode = ref.watch(themeModeProvider);
    final reduceMotion = ref.watch(reduceMotionProvider);
    final settings =
        ref.watch(settingsProvider) ??
        ref.watch(dashboardProvider).valueOrNull?.settings;
    final devicesAsync = ref.watch(devicesProvider);

    if (settings != null && !_hydrated) {
      _hydrateFrom(settings);
    }

    return RefreshIndicator(
      onRefresh: () async {
        ref.invalidate(dashboardProvider);
        ref.invalidate(devicesProvider);
      },
      child: ListView(
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 108),
        children: [
          Text('Settings', style: theme.textTheme.headlineSmall),
          const SizedBox(height: 4),
          Text(
            'Tampilan, ambang batas sensor, otomatisasi, perangkat IoT, dan server.',
            style: theme.textTheme.bodySmall,
          ),
          const SizedBox(height: 18),

          // ── 1. Appearance (Tampilan) ──
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Tampilan', style: theme.textTheme.titleMedium),
                const SizedBox(height: 14),
                Row(
                  children: [
                    Expanded(
                      child: _ThemeOptionPill(
                        label: 'Gelap',
                        icon: Icons.dark_mode_outlined,
                        active: themeMode == ThemeMode.dark,
                        isDark: isDark,
                        onTap: () => _setTheme(false),
                      ),
                    ),
                    const SizedBox(width: 10),
                    Expanded(
                      child: _ThemeOptionPill(
                        label: 'Terang',
                        icon: Icons.light_mode_outlined,
                        active: themeMode == ThemeMode.light,
                        isDark: isDark,
                        onTap: () => _setTheme(true),
                      ),
                    ),
                  ],
                ),
                const Divider(height: 26),
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'Kurangi Animasi (Reduce Motion)',
                            style: theme.textTheme.bodyMedium,
                          ),
                          Text(
                            'Hentikan animasi ikan & transisi berat untuk hemat daya',
                            style: theme.textTheme.labelSmall,
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(width: 12),
                    LiquidSwitch(
                      value: reduceMotion,
                      onChanged: _setReduceMotion,
                    ),
                  ],
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),

          // ── 2. Pengaturan Umum & Ambang Batas Sensor ──
          if (settings != null) ...[
            GlassCard(
              variant: GlassVariant.frosted,
              padding: const EdgeInsets.all(20),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    'Pengaturan Akuarium',
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 14),
                  TextField(
                    controller: _nameCtrl,
                    decoration: const InputDecoration(
                      labelText: 'Nama Akuarium',
                    ),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _descCtrl,
                    decoration: const InputDecoration(labelText: 'Deskripsi'),
                  ),
                  const SizedBox(height: 12),
                  TextField(
                    controller: _fishCtrl,
                    keyboardType: TextInputType.number,
                    decoration: const InputDecoration(
                      labelText: 'Jumlah Ikan (Konfigurasi)',
                    ),
                  ),
                  const Divider(height: 28),
                  Text(
                    'Ambang Batas Sensor',
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    'Sesuaikan batas default ini dengan kebutuhan spesies ikan Anda.',
                    style: theme.textTheme.labelSmall,
                  ),
                  const SizedBox(height: 12),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _tempMinCtrl,
                          keyboardType: const TextInputType.numberWithOptions(
                            decimal: true,
                          ),
                          decoration: const InputDecoration(
                            labelText: 'Suhu Min (°C)',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _tempMaxCtrl,
                          keyboardType: const TextInputType.numberWithOptions(
                            decimal: true,
                          ),
                          decoration: const InputDecoration(
                            labelText: 'Suhu Max (°C)',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _phMinCtrl,
                          keyboardType: const TextInputType.numberWithOptions(
                            decimal: true,
                          ),
                          decoration: const InputDecoration(
                            labelText: 'pH Min',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _phMaxCtrl,
                          keyboardType: const TextInputType.numberWithOptions(
                            decimal: true,
                          ),
                          decoration: const InputDecoration(
                            labelText: 'pH Max',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _wlMinCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Air Min (%)',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _wlMaxCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Air Max (%)',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const Divider(height: 28),
                  Text(
                    'Otomatisasi Pakan & Air',
                    style: theme.textTheme.titleMedium,
                  ),
                  const SizedBox(height: 12),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _feedGramsCtrl,
                          keyboardType: const TextInputType.numberWithOptions(
                            decimal: true,
                          ),
                          decoration: const InputDecoration(
                            labelText: 'Porsi Default (g)',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _feedMaxCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Maks Pakan/Hari',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  TextField(
                    controller: _feedCooldownCtrl,
                    keyboardType: TextInputType.number,
                    decoration: const InputDecoration(
                      labelText: 'Cooldown Pakan (detik)',
                    ),
                  ),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _wcTargetCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Target Air (%)',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _wcPctCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Persen Ganti (%)',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 10),
                  Row(
                    children: [
                      Expanded(
                        child: TextField(
                          controller: _wcSafeMinCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Batas Aman Air Min (%)',
                          ),
                        ),
                      ),
                      const SizedBox(width: 10),
                      Expanded(
                        child: TextField(
                          controller: _wcSafeMaxCtrl,
                          keyboardType: TextInputType.number,
                          decoration: const InputDecoration(
                            labelText: 'Batas Aman Air Max (%)',
                          ),
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 16),
                  AppButton(
                    label: _savingSettings ? 'Menyimpan…' : 'Simpan Pengaturan',
                    icon: Icons.check_rounded,
                    variant: AppButtonVariant.primary,
                    expand: true,
                    onPressed: _savingSettings
                        ? null
                        : () => _saveSettings(settings),
                  ),
                ],
              ),
            ),
            const SizedBox(height: 16),
          ],

          // ── 3. Device & MQTT Management ──
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: devicesAsync.when(
              loading: () => const Center(
                child: Padding(
                  padding: EdgeInsets.all(12),
                  child: CircularProgressIndicator(strokeWidth: 2),
                ),
              ),
              error: (e, _) => Text(
                'Gagal memuat info perangkat: $e',
                style: theme.textTheme.bodySmall,
              ),
              data: (resp) {
                final dev = resp.devices.isNotEmpty ? resp.devices.first : null;
                final isSim = dev?.mode != DeviceMode.hardware;
                return Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text(
                          'Perangkat IoT & MQTT',
                          style: theme.textTheme.titleMedium,
                        ),
                        StatusBadge(
                          label: isSim ? 'SIMULASI' : 'HARDWARE',
                          tone: isSim ? StatusTone.neutral : StatusTone.success,
                        ),
                      ],
                    ),
                    const SizedBox(height: 12),
                    if (dev != null) ...[
                      _InfoRow(label: 'Perangkat', value: dev.name),
                      const Divider(height: 16),
                      _InfoRow(label: 'Device ID', value: dev.id),
                      const Divider(height: 16),
                      _InfoRow(
                        label: 'Firmware',
                        value: dev.firmwareVersion ?? '—',
                      ),
                      const Divider(height: 16),
                    ],
                    _InfoRow(
                      label: 'Broker MQTT',
                      value: '${resp.mqtt.brokerHost}:${resp.mqtt.brokerPort}',
                    ),
                    const Divider(height: 16),
                    _InfoRow(label: 'Status MQTT', value: resp.mqtt.status),
                    const SizedBox(height: 14),
                    Wrap(
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        AppButton(
                          label: 'Mode Simulasi',
                          variant: isSim
                              ? AppButtonVariant.primary
                              : AppButtonVariant.normal,
                          small: true,
                          onPressed: _busyDevice
                              ? null
                              : () => _switchMode(DeviceMode.simulation),
                        ),
                        AppButton(
                          label: 'Mode Hardware',
                          variant: !isSim
                              ? AppButtonVariant.primary
                              : AppButtonVariant.normal,
                          small: true,
                          onPressed: _busyDevice
                              ? null
                              : () => _switchMode(DeviceMode.hardware),
                        ),
                        AppButton(
                          label: 'Uji MQTT',
                          small: true,
                          onPressed: _busyDevice ? null : _testMqtt,
                        ),
                        if (isSim)
                          AppButton(
                            label: 'Reset Simulator',
                            variant: AppButtonVariant.ghost,
                            small: true,
                            onPressed: _busyDevice ? null : _resetSimulator,
                          ),
                      ],
                    ),
                  ],
                );
              },
            ),
          ),
          const SizedBox(height: 16),

          // ── 4. Server & Akun ──
          GlassCard(
            variant: GlassVariant.frosted,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text('Akun & Server', style: theme.textTheme.titleMedium),
                    const StatusBadge(label: 'Aktif', tone: StatusTone.success),
                  ],
                ),
                const SizedBox(height: 12),
                _InfoRow(label: 'Pengguna', value: user?.displayName ?? '—'),
                const Divider(height: 16),
                _InfoRow(label: 'Username', value: user?.username ?? '—'),
                const Divider(height: 16),
                InkWell(
                  borderRadius: BorderRadius.circular(10),
                  onTap: () => _editBaseUrl(baseUrl),
                  child: Padding(
                    padding: const EdgeInsets.symmetric(vertical: 2),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        Text('Base URL', style: theme.textTheme.bodyMedium),
                        Flexible(
                          child: Row(
                            mainAxisSize: MainAxisSize.min,
                            children: [
                              Flexible(
                                child: Text(
                                  baseUrl,
                                  textAlign: TextAlign.end,
                                  overflow: TextOverflow.ellipsis,
                                  style: theme.textTheme.bodySmall,
                                ),
                              ),
                              const SizedBox(width: 6),
                              Icon(
                                Icons.edit_outlined,
                                size: 14,
                                color: theme.colorScheme.onSurfaceVariant,
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 16),

          AppButton(
            label: 'Keluar',
            icon: Icons.logout_rounded,
            variant: AppButtonVariant.danger,
            expand: true,
            onPressed: () => ref.read(authControllerProvider).signOut(),
          ),
        ],
      ),
    );
  }
}

class _ThemeOptionPill extends StatelessWidget {
  const _ThemeOptionPill({
    required this.label,
    required this.icon,
    required this.active,
    required this.isDark,
    required this.onTap,
  });

  final String label;
  final IconData icon;
  final bool active;
  final bool isDark;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final bg = active
        ? (isDark ? const Color(0x26FFFFFF) : const Color(0xEB121418))
        : (isDark ? const Color(0x0AFFFFFF) : const Color(0x55FFFFFF));
    final border = active
        ? (isDark ? const Color(0x47FFFFFF) : const Color(0xEB121418))
        : (isDark ? const Color(0x14FFFFFF) : const Color(0x1C121418));
    final fg = active
        ? Colors.white
        : (isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight);

    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: AppTokens.durationIn,
        curve: AppTokens.easeFluid,
        height: 42,
        decoration: BoxDecoration(
          color: bg,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(color: border),
        ),
        child: Row(
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            Icon(icon, size: 17, color: fg),
            const SizedBox(width: 8),
            Text(
              label,
              style: TextStyle(
                fontSize: 13.5,
                fontWeight: FontWeight.w500,
                color: fg,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _InfoRow extends StatelessWidget {
  const _InfoRow({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Row(
      mainAxisAlignment: MainAxisAlignment.spaceBetween,
      children: [
        Text(label, style: theme.textTheme.bodyMedium),
        const SizedBox(width: 12),
        Flexible(
          child: Text(
            value,
            textAlign: TextAlign.end,
            overflow: TextOverflow.ellipsis,
            style: theme.textTheme.bodySmall,
          ),
        ),
      ],
    );
  }
}
