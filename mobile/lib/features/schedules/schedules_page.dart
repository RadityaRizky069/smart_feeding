import 'dart:ui' show FontFeature;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../models/feeding.dart';
import '../../models/water_change.dart';
import '../../shared/widgets/app_background.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/liquid_switch.dart';
import '../realtime/realtime_providers.dart';

const kScheduleDays = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];

final feedingSchedulesProvider = FutureProvider<List<FeedingSchedule>>(
  (ref) => ref.read(aquasenseApiProvider).feedingSchedules(),
);

final waterSchedulesProvider = FutureProvider<List<WaterChangeSchedule>>(
  (ref) => ref.read(aquasenseApiProvider).waterChangeSchedules(),
);

/// Schedules — port 1:1 dari `frontend/src/pages/schedules.rs`:
/// Dua tab (Feeding Schedule / Water Change Schedule), filter hari,
/// layout timeline Liquid Glass, dan form CRUD bottom sheet.
class SchedulesPage extends ConsumerStatefulWidget {
  const SchedulesPage({super.key, this.embedded = true});

  final bool embedded;

  @override
  ConsumerState<SchedulesPage> createState() => _SchedulesPageState();
}

class _SchedulesPageState extends ConsumerState<SchedulesPage> {
  bool _feedingTab = true;
  String? _dayFilter;

  void _toast(ToastKind kind, String title, String body) {
    ref.read(toastProvider.notifier).state = AppToast(
      kind: kind,
      title: title,
      body: body,
    );
  }

  Future<bool> _confirm(String title, String body, String action) async {
    final result = await showDialog<bool>(
      context: context,
      builder: (ctx) => Dialog(
        backgroundColor: Colors.transparent,
        child: GlassCard(
          variant: GlassVariant.smoke,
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
                    small: true,
                    onPressed: () => Navigator.of(ctx).pop(false),
                  ),
                  const SizedBox(width: 8),
                  AppButton(
                    label: action,
                    variant: AppButtonVariant.danger,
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
    return result ?? false;
  }

  Future<void> _openForm({
    FeedingSchedule? feeding,
    WaterChangeSchedule? water,
  }) async {
    final saved = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => _ScheduleFormSheet(
        feedingTab: _feedingTab,
        existingFeeding: feeding,
        existingWater: water,
      ),
    );
    if (saved == true) {
      _toast(ToastKind.success, 'Schedules', 'Jadwal berhasil disimpan.');
    }
  }

  Future<void> _toggleFeeding(FeedingSchedule s) async {
    try {
      await ref
          .read(aquasenseApiProvider)
          .updateFeedingSchedule(
            s.id,
            label: s.label,
            timeHhmm: s.timeHhmm,
            days: s.days,
            portionSize: s.portionSize,
            portionGrams: s.portionGrams,
            enabled: !s.enabled,
          );
      ref.invalidate(feedingSchedulesProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  Future<void> _toggleWater(WaterChangeSchedule s) async {
    try {
      await ref
          .read(aquasenseApiProvider)
          .updateWaterChangeSchedule(
            s.id,
            label: s.label,
            timeHhmm: s.timeHhmm,
            days: s.days,
            targetChangePercent: s.targetChangePercent,
            targetLevelPercent: s.targetLevelPercent,
            enabled: !s.enabled,
          );
      ref.invalidate(waterSchedulesProvider);
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  Future<void> _deleteFeeding(FeedingSchedule s) async {
    final ok = await _confirm(
      'Hapus jadwal pakan?',
      '"${s.label}" pukul ${s.timeHhmm} akan dihapus permanen.',
      'Hapus',
    );
    if (!ok) return;
    try {
      await ref.read(aquasenseApiProvider).deleteFeedingSchedule(s.id);
      ref.invalidate(feedingSchedulesProvider);
      _toast(ToastKind.success, 'Schedules', 'Jadwal pakan dihapus.');
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  Future<void> _deleteWater(WaterChangeSchedule s) async {
    final ok = await _confirm(
      'Hapus jadwal ganti air?',
      '"${s.label}" pukul ${s.timeHhmm} akan dihapus permanen.',
      'Hapus',
    );
    if (!ok) return;
    try {
      await ref.read(aquasenseApiProvider).deleteWaterChangeSchedule(s.id);
      ref.invalidate(waterSchedulesProvider);
      _toast(ToastKind.success, 'Schedules', 'Jadwal pergantian air dihapus.');
    } on ApiFailure catch (e) {
      _toast(ToastKind.danger, 'Gagal', e.message);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final feedingAsync = ref.watch(feedingSchedulesProvider);
    final waterAsync = ref.watch(waterSchedulesProvider);

    final body = Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text('Schedules', style: theme.textTheme.headlineSmall),
                    const SizedBox(height: 4),
                    Text(
                      'Atur otomatisasi jadwal pemberian pakan & pergantian air.',
                      style: theme.textTheme.bodySmall,
                    ),
                  ],
                ),
              ),
              const SizedBox(width: 8),
              AppButton(
                label: 'Tambah',
                icon: Icons.add_rounded,
                variant: AppButtonVariant.primary,
                small: true,
                onPressed: _openForm,
              ),
            ],
          ),
        ),
        const SizedBox(height: 16),

        // Segmented Liquid Glass Tabs
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: GlassCard(
            variant: GlassVariant.sheer,
            radius: AppTokens.radiusPill,
            padding: const EdgeInsets.all(4),
            child: Row(
              children: [
                Expanded(
                  child: _TabPill(
                    label: 'Feeding Schedule',
                    active: _feedingTab,
                    onTap: () => setState(() => _feedingTab = true),
                  ),
                ),
                const SizedBox(width: 4),
                Expanded(
                  child: _TabPill(
                    label: 'Water Change',
                    active: !_feedingTab,
                    onTap: () => setState(() => _feedingTab = false),
                  ),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),

        // Filter Hari
        SizedBox(
          height: 34,
          child: ListView(
            padding: const EdgeInsets.symmetric(horizontal: 16),
            scrollDirection: Axis.horizontal,
            children: [
              _DayFilterPill(
                label: 'Semua',
                selected: _dayFilter == null,
                isDark: isDark,
                onTap: () => setState(() => _dayFilter = null),
              ),
              for (final d in kScheduleDays)
                Padding(
                  padding: const EdgeInsets.only(left: 6),
                  child: _DayFilterPill(
                    label: d,
                    selected: _dayFilter == d,
                    isDark: isDark,
                    onTap: () => setState(() => _dayFilter = d),
                  ),
                ),
            ],
          ),
        ),
        const SizedBox(height: 10),

        Expanded(
          child: RefreshIndicator(
            onRefresh: () async {
              ref.invalidate(feedingSchedulesProvider);
              ref.invalidate(waterSchedulesProvider);
            },
            child: _feedingTab
                ? feedingAsync.when(
                    loading: () => const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                    error: (e, _) => _errorView('Gagal memuat jadwal: $e'),
                    data: (items) {
                      final filtered = _dayFilter == null
                          ? items
                          : items
                                .where((s) => s.days.contains(_dayFilter))
                                .toList();
                      if (filtered.isEmpty) {
                        return _emptyView(
                          'Belum ada jadwal pemberian pakan untuk filter ini.',
                        );
                      }
                      return ListView.separated(
                        padding: const EdgeInsets.fromLTRB(16, 4, 16, 108),
                        itemCount: filtered.length,
                        separatorBuilder: (_, _) => const SizedBox(height: 10),
                        itemBuilder: (_, i) {
                          final s = filtered[i];
                          return _ScheduleTimelineTile(
                            time: s.timeHhmm,
                            label: s.label,
                            detail:
                                '${s.portionGrams.toStringAsFixed(1)} g (${s.portionSize}) • ${s.days.join(', ')}',
                            enabled: s.enabled,
                            onToggle: () => _toggleFeeding(s),
                            onEdit: () => _openForm(feeding: s),
                            onDelete: () => _deleteFeeding(s),
                          );
                        },
                      );
                    },
                  )
                : waterAsync.when(
                    loading: () => const Center(
                      child: CircularProgressIndicator(strokeWidth: 2),
                    ),
                    error: (e, _) => _errorView('Gagal memuat jadwal: $e'),
                    data: (items) {
                      final filtered = _dayFilter == null
                          ? items
                          : items
                                .where((s) => s.days.contains(_dayFilter))
                                .toList();
                      if (filtered.isEmpty) {
                        return _emptyView(
                          'Belum ada jadwal pergantian air untuk filter ini.',
                        );
                      }
                      return ListView.separated(
                        padding: const EdgeInsets.fromLTRB(16, 4, 16, 108),
                        itemCount: filtered.length,
                        separatorBuilder: (_, _) => const SizedBox(height: 10),
                        itemBuilder: (_, i) {
                          final s = filtered[i];
                          return _ScheduleTimelineTile(
                            time: s.timeHhmm,
                            label: s.label,
                            detail:
                                'Ganti ${s.targetChangePercent.toStringAsFixed(0)}% → Target ${s.targetLevelPercent.toStringAsFixed(0)}% • ${s.days.join(', ')}',
                            enabled: s.enabled,
                            onToggle: () => _toggleWater(s),
                            onEdit: () => _openForm(water: s),
                            onDelete: () => _deleteWater(s),
                          );
                        },
                      );
                    },
                  ),
          ),
        ),
      ],
    );

    if (widget.embedded) return body;

    return Scaffold(
      body: AppBackground(
        child: SafeArea(
          child: Column(
            children: [
              Align(
                alignment: Alignment.centerLeft,
                child: IconButton(
                  icon: const Icon(Icons.arrow_back_rounded),
                  onPressed: () => Navigator.of(context).pop(),
                ),
              ),
              Expanded(child: body),
            ],
          ),
        ),
      ),
    );
  }

  Widget _emptyView(String msg) => ListView(
    padding: const EdgeInsets.all(16),
    children: [
      GlassCard(
        variant: GlassVariant.sheer,
        child: Text(msg, style: Theme.of(context).textTheme.bodySmall),
      ),
    ],
  );

  Widget _errorView(String msg) => ListView(
    padding: const EdgeInsets.all(16),
    children: [
      GlassCard(child: Text(msg, style: Theme.of(context).textTheme.bodySmall)),
    ],
  );
}

class _TabPill extends StatelessWidget {
  const _TabPill({
    required this.label,
    required this.active,
    required this.onTap,
  });

  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: AppTokens.durationIn,
        curve: AppTokens.easeFluid,
        height: 36,
        alignment: Alignment.center,
        decoration: BoxDecoration(
          color: active
              ? (isDark ? const Color(0x26FFFFFF) : const Color(0xEB121418))
              : Colors.transparent,
          borderRadius: BorderRadius.circular(AppTokens.radiusPill),
          border: active
              ? Border.all(
                  color: isDark
                      ? const Color(0x3DFFFFFF)
                      : const Color(0xEB121418),
                )
              : null,
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 13.2,
            fontWeight: FontWeight.w500,
            color: active
                ? Colors.white
                : (isDark
                      ? AppTokens.textSecondaryDark
                      : AppTokens.textSecondaryLight),
          ),
        ),
      ),
    );
  }
}

class _DayFilterPill extends StatelessWidget {
  const _DayFilterPill({
    required this.label,
    required this.selected,
    required this.isDark,
    required this.onTap,
  });

  final String label;
  final bool selected;
  final bool isDark;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: AppTokens.durationIn,
        curve: AppTokens.easeFluid,
        alignment: Alignment.center,
        padding: const EdgeInsets.symmetric(horizontal: 12),
        decoration: BoxDecoration(
          color: selected
              ? (isDark ? const Color(0x26FFFFFF) : const Color(0xEB121418))
              : (isDark ? const Color(0x0AFFFFFF) : const Color(0x55FFFFFF)),
          borderRadius: BorderRadius.circular(AppTokens.radiusPill),
          border: Border.all(
            color: selected
                ? (isDark ? const Color(0x45FFFFFF) : const Color(0xEB121418))
                : (isDark ? const Color(0x14FFFFFF) : const Color(0x1C121418)),
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12.2,
            fontWeight: FontWeight.w500,
            color: selected
                ? Colors.white
                : (isDark
                      ? AppTokens.textSecondaryDark
                      : AppTokens.textSecondaryLight),
          ),
        ),
      ),
    );
  }
}

class _ScheduleTimelineTile extends StatelessWidget {
  const _ScheduleTimelineTile({
    required this.time,
    required this.label,
    required this.detail,
    required this.enabled,
    required this.onToggle,
    required this.onEdit,
    required this.onDelete,
  });

  final String time;
  final String label;
  final String detail;
  final bool enabled;
  final VoidCallback onToggle;
  final VoidCallback onEdit;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Opacity(
      opacity: enabled ? 1.0 : 0.56,
      child: GlassCard(
        variant: GlassVariant.frosted,
        padding: const EdgeInsets.all(16),
        radius: 20,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Text(
                  time,
                  style: theme.textTheme.titleLarge?.copyWith(
                    fontFeatures: const [FontFeature.tabularFigures()],
                  ),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        label,
                        style: theme.textTheme.titleSmall,
                        overflow: TextOverflow.ellipsis,
                      ),
                      const SizedBox(height: 2),
                      Text(
                        detail,
                        style: theme.textTheme.labelSmall,
                        maxLines: 2,
                        overflow: TextOverflow.ellipsis,
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: 8),
                LiquidSwitch(
                  value: enabled,
                  onChanged: (_) => onToggle(),
                ),
              ],
            ),
            const SizedBox(height: 10),
            Row(
              mainAxisAlignment: MainAxisAlignment.end,
              children: [
                AppButton(
                  label: 'Edit',
                  icon: Icons.edit_outlined,
                  variant: AppButtonVariant.ghost,
                  small: true,
                  onPressed: onEdit,
                ),
                const SizedBox(width: 4),
                AppButton(
                  label: 'Hapus',
                  icon: Icons.delete_outline_rounded,
                  variant: AppButtonVariant.danger,
                  small: true,
                  onPressed: onDelete,
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

class _ScheduleFormSheet extends ConsumerStatefulWidget {
  const _ScheduleFormSheet({
    required this.feedingTab,
    this.existingFeeding,
    this.existingWater,
  });

  final bool feedingTab;
  final FeedingSchedule? existingFeeding;
  final WaterChangeSchedule? existingWater;

  @override
  ConsumerState<_ScheduleFormSheet> createState() => _ScheduleFormSheetState();
}

class _ScheduleFormSheetState extends ConsumerState<_ScheduleFormSheet> {
  late final TextEditingController _labelCtrl;
  late final TextEditingController _timeCtrl;
  late final TextEditingController _num1Ctrl;
  late final TextEditingController _num2Ctrl;
  late String _portionSize;
  late Set<String> _days;
  late bool _enabled;
  bool _saving = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    if (widget.feedingTab) {
      final f = widget.existingFeeding;
      _labelCtrl = TextEditingController(text: f?.label ?? 'Pakan Harian');
      _timeCtrl = TextEditingController(text: f?.timeHhmm ?? '08:00');
      _portionSize = f?.portionSize ?? 'sedang';
      _num1Ctrl = TextEditingController(
        text: (f?.portionGrams ?? 3.5).toStringAsFixed(1),
      );
      _num2Ctrl = TextEditingController();
      _days = (f?.days ?? kScheduleDays).toSet();
      _enabled = f?.enabled ?? true;
    } else {
      final w = widget.existingWater;
      _labelCtrl = TextEditingController(
        text: w?.label ?? 'Pergantian Air Rutin',
      );
      _timeCtrl = TextEditingController(text: w?.timeHhmm ?? '09:00');
      _portionSize = 'sedang';
      _num1Ctrl = TextEditingController(
        text: (w?.targetChangePercent ?? 20.0).toStringAsFixed(0),
      );
      _num2Ctrl = TextEditingController(
        text: (w?.targetLevelPercent ?? 88.0).toStringAsFixed(0),
      );
      _days = (w?.days ?? const ['Min']).toSet();
      _enabled = w?.enabled ?? true;
    }
  }

  @override
  void dispose() {
    _labelCtrl.dispose();
    _timeCtrl.dispose();
    _num1Ctrl.dispose();
    _num2Ctrl.dispose();
    super.dispose();
  }

  Future<void> _pickTime() async {
    final parts = _timeCtrl.text.split(':');
    final initial = TimeOfDay(
      hour: (int.tryParse(parts.first) ?? 8).clamp(0, 23),
      minute: (parts.length > 1 ? (int.tryParse(parts[1]) ?? 0) : 0).clamp(0, 59),
    );
    final picked = await showTimePicker(context: context, initialTime: initial);
    if (picked != null) {
      final hh = picked.hour.toString().padLeft(2, '0');
      final mm = picked.minute.toString().padLeft(2, '0');
      setState(() => _timeCtrl.text = '$hh:$mm');
    }
  }

  Future<void> _submit() async {
    if (_saving) return;
    final label = _labelCtrl.text.trim();
    final time = _timeCtrl.text.trim();
    if (label.isEmpty) {
      setState(() => _error = 'Nama jadwal wajib diisi.');
      return;
    }
    if (!RegExp(r'^\d{2}:\d{2}$').hasMatch(time)) {
      setState(() => _error = 'Format jam harus HH:MM (mis. 07:30).');
      return;
    }
    if (_days.isEmpty) {
      setState(() => _error = 'Pilih minimal satu hari.');
      return;
    }

    final orderedDays = kScheduleDays.where(_days.contains).toList();
    setState(() {
      _saving = true;
      _error = null;
    });

    try {
      final api = ref.read(aquasenseApiProvider);
      if (widget.feedingTab) {
        final grams = double.tryParse(_num1Ctrl.text.trim()) ?? 3.5;
        if (widget.existingFeeding != null) {
          await api.updateFeedingSchedule(
            widget.existingFeeding!.id,
            label: label,
            timeHhmm: time,
            days: orderedDays,
            portionSize: _portionSize,
            portionGrams: grams,
            enabled: _enabled,
          );
        } else {
          await api.createFeedingSchedule(
            label: label,
            timeHhmm: time,
            days: orderedDays,
            portionSize: _portionSize,
            portionGrams: grams,
            enabled: _enabled,
          );
        }
        ref.invalidate(feedingSchedulesProvider);
      } else {
        final pct = double.tryParse(_num1Ctrl.text.trim()) ?? 20.0;
        final target = double.tryParse(_num2Ctrl.text.trim()) ?? 88.0;
        if (widget.existingWater != null) {
          await api.updateWaterChangeSchedule(
            widget.existingWater!.id,
            label: label,
            timeHhmm: time,
            days: orderedDays,
            targetChangePercent: pct,
            targetLevelPercent: target,
            enabled: _enabled,
          );
        } else {
          await api.createWaterChangeSchedule(
            label: label,
            timeHhmm: time,
            days: orderedDays,
            targetChangePercent: pct,
            targetLevelPercent: target,
            enabled: _enabled,
          );
        }
        ref.invalidate(waterSchedulesProvider);
      }
      if (mounted) Navigator.of(context).pop(true);
    } on ApiFailure catch (e) {
      setState(() {
        _saving = false;
        _error = e.message;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final isDark = theme.brightness == Brightness.dark;
    final bottomInset = MediaQuery.of(context).viewInsets.bottom;

    return Padding(
      padding: EdgeInsets.fromLTRB(12, 24, 12, bottomInset + 16),
      child: GlassCard(
        variant: GlassVariant.smoke,
        radius: 26,
        padding: const EdgeInsets.all(22),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                widget.feedingTab
                    ? (widget.existingFeeding != null
                          ? 'Edit Jadwal Pakan'
                          : 'Tambah Jadwal Pakan')
                    : (widget.existingWater != null
                          ? 'Edit Jadwal Pergantian Air'
                          : 'Tambah Jadwal Pergantian Air'),
                style: theme.textTheme.titleLarge,
              ),
              const SizedBox(height: 16),
              TextField(
                controller: _labelCtrl,
                decoration: const InputDecoration(labelText: 'Nama Jadwal'),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: _timeCtrl,
                readOnly: true,
                onTap: _pickTime,
                decoration: const InputDecoration(
                  labelText: 'Waktu (HH:MM)',
                  suffixIcon: Icon(Icons.schedule_rounded, size: 19),
                ),
              ),
              const SizedBox(height: 12),
              if (widget.feedingTab) ...[
                Wrap(
                  spacing: 8,
                  children: [
                    for (final p in const [
                      ('kecil', 'Kecil', 2.0),
                      ('sedang', 'Sedang', 3.5),
                      ('besar', 'Besar', 5.0),
                    ])
                      _DayFilterPill(
                        label: p.$2,
                        selected: _portionSize == p.$1,
                        isDark: isDark,
                        onTap: () => setState(() {
                          _portionSize = p.$1;
                          _num1Ctrl.text = p.$3.toStringAsFixed(1);
                        }),
                      ),
                  ],
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _num1Ctrl,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: const InputDecoration(
                    labelText: 'Berat Porsi (gram)',
                  ),
                ),
              ] else
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: _num1Ctrl,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(
                          labelText: 'Persen Ganti (%)',
                        ),
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: TextField(
                        controller: _num2Ctrl,
                        keyboardType: TextInputType.number,
                        decoration: const InputDecoration(
                          labelText: 'Target Level (%)',
                        ),
                      ),
                    ),
                  ],
                ),
              const SizedBox(height: 14),
              Text('Hari Aktif', style: theme.textTheme.labelMedium),
              const SizedBox(height: 8),
              Wrap(
                spacing: 6,
                runSpacing: 6,
                children: [
                  for (final d in kScheduleDays)
                    _DayFilterPill(
                      label: d,
                      selected: _days.contains(d),
                      isDark: isDark,
                      onTap: () => setState(() {
                        if (_days.contains(d)) {
                          _days.remove(d);
                        } else {
                          _days.add(d);
                        }
                      }),
                    ),
                ],
              ),
              const SizedBox(height: 14),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text('Aktifkan jadwal', style: theme.textTheme.bodyMedium),
                  LiquidSwitch(
                    value: _enabled,
                    onChanged: (v) => setState(() => _enabled = v),
                  ),
                ],
              ),
              if (_error != null) ...[
                const SizedBox(height: 10),
                Text(
                  _error!,
                  style: theme.textTheme.bodySmall?.copyWith(
                    color: theme.colorScheme.error,
                  ),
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
                    onPressed: () => Navigator.of(context).pop(false),
                  ),
                  const SizedBox(width: 8),
                  AppButton(
                    label: _saving ? 'Menyimpan…' : 'Simpan Jadwal',
                    variant: AppButtonVariant.primary,
                    small: true,
                    onPressed: _saving ? null : _submit,
                  ),
                ],
              ),
            ],
          ),
        ),
      ),
    );
  }
}
