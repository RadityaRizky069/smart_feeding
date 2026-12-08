import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../models/feeding.dart';
import '../../models/water_change.dart';
import '../../shared/widgets/app_button.dart';
import '../../shared/widgets/glass_card.dart';
import '../../shared/widgets/status_badge.dart';

/// Nama hari pendek — sama dengan `DAYS` di frontend/src/pages/schedules.rs.
const kScheduleDays = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];

/// Daftar jadwal pakan — diambil ulang lewat invalidate setelah CRUD.
final feedingSchedulesProvider = FutureProvider<List<FeedingSchedule>>(
  (ref) => ref.read(aquasenseApiProvider).feedingSchedules(),
);

/// Daftar jadwal pergantian air.
final waterSchedulesProvider = FutureProvider<List<WaterChangeSchedule>>(
  (ref) => ref.read(aquasenseApiProvider).waterChangeSchedules(),
);

/// Jadwal — halaman push dari Kontrol untuk kelola jadwal pakan & ganti air
/// (tabs + filter hari + form, mengikuti schedules.rs di web).
class SchedulesPage extends ConsumerStatefulWidget {
  const SchedulesPage({super.key});

  @override
  ConsumerState<SchedulesPage> createState() => _SchedulesPageState();
}

class _SchedulesPageState extends ConsumerState<SchedulesPage> {
  bool _feedingTab = true;
  String? _dayFilter; // null = semua hari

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

  Future<void> _openForm({
    FeedingSchedule? feeding,
    WaterChangeSchedule? water,
  }) async {
    final saved = await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (_) => _ScheduleForm(
        feedingTab: _feedingTab,
        existingFeeding: feeding,
        existingWater: water,
      ),
    );
    if (saved == true) _snack('Jadwal berhasil disimpan.');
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
      _snack(e.message, error: true);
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
      _snack(e.message, error: true);
    }
  }

  Future<void> _deleteFeeding(FeedingSchedule s) async {
    final ok = await _confirm(
      'Hapus jadwal?',
      '"${s.label}" pukul ${s.timeHhmm} akan dihapus permanen.',
      'Hapus',
    );
    if (!ok) return;
    try {
      await ref.read(aquasenseApiProvider).deleteFeedingSchedule(s.id);
      ref.invalidate(feedingSchedulesProvider);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    }
  }

  Future<void> _deleteWater(WaterChangeSchedule s) async {
    final ok = await _confirm(
      'Hapus jadwal?',
      '"${s.label}" pukul ${s.timeHhmm} akan dihapus permanen.',
      'Hapus',
    );
    if (!ok) return;
    try {
      await ref.read(aquasenseApiProvider).deleteWaterChangeSchedule(s.id);
      ref.invalidate(waterSchedulesProvider);
    } on ApiFailure catch (e) {
      _snack(e.message, error: true);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return Scaffold(
      appBar: AppBar(title: const Text('Jadwal')),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 24),
        children: [
          // ── Tabs pakan / ganti air ──
          SegmentedButton<String>(
            segments: const [
              ButtonSegment(
                value: 'feeding',
                label: Text('Pakan'),
                icon: Icon(Icons.pets_outlined),
              ),
              ButtonSegment(
                value: 'water',
                label: Text('Ganti Air'),
                icon: Icon(Icons.waves_outlined),
              ),
            ],
            selected: {_feedingTab ? 'feeding' : 'water'},
            onSelectionChanged: (v) =>
                setState(() => _feedingTab = v.first == 'feeding'),
          ),
          const SizedBox(height: 14),

          // ── Filter hari (pil, seperti kalender di web) ──
          SizedBox(
            height: 34,
            child: ListView(
              scrollDirection: Axis.horizontal,
              children: [
                _DayPill(
                  label: 'Semua',
                  selected: _dayFilter == null,
                  onTap: () => setState(() => _dayFilter = null),
                ),
                for (final day in kScheduleDays) ...[
                  const SizedBox(width: 8),
                  _DayPill(
                    label: day,
                    selected: _dayFilter == day,
                    onTap: () => setState(
                      () => _dayFilter = _dayFilter == day ? null : day,
                    ),
                  ),
                ],
              ],
            ),
          ),
          const SizedBox(height: 14),

          AppButton(
            label: _feedingTab ? 'Tambah Jadwal Pakan' : 'Tambah Jadwal Air',
            icon: Icons.add,
            variant: AppButtonVariant.primary,
            expand: true,
            onPressed: () => _openForm(),
          ),
          const SizedBox(height: 14),

          if (_feedingTab) _buildFeedingList(theme) else _buildWaterList(theme),
        ],
      ),
    );
  }

  Widget _buildFeedingList(ThemeData theme) {
    final async = ref.watch(feedingSchedulesProvider);
    return async.when(
      loading: () => const Padding(
        padding: EdgeInsets.all(32),
        child: Center(child: CircularProgressIndicator()),
      ),
      error: (e, _) => GlassCard(child: Text('Gagal memuat jadwal: $e')),
      data: (items) {
        final visible =
            items
                .where((s) => _dayFilter == null || s.days.contains(_dayFilter))
                .toList()
              ..sort((a, b) => a.timeHhmm.compareTo(b.timeHhmm));
        if (visible.isEmpty) {
          return GlassCard(
            child: Text(
              _dayFilter == null
                  ? 'Belum ada jadwal pakan. Tambahkan lewat tombol di atas.'
                  : 'Tidak ada jadwal pakan pada hari $_dayFilter.',
              style: theme.textTheme.bodySmall,
            ),
          );
        }
        return Column(
          children: [
            for (final s in visible)
              Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: _ScheduleTile(
                  time: s.timeHhmm,
                  title: s.label,
                  subtitle:
                      '${s.portionSize} (${s.portionGrams.toStringAsFixed(1)} g) • '
                      '${s.days.isEmpty ? 'setiap hari' : s.days.join(', ')}',
                  enabled: s.enabled,
                  onToggle: () => _toggleFeeding(s),
                  onEdit: () => _openForm(feeding: s),
                  onDelete: () => _deleteFeeding(s),
                ),
              ),
          ],
        );
      },
    );
  }

  Widget _buildWaterList(ThemeData theme) {
    final async = ref.watch(waterSchedulesProvider);
    return async.when(
      loading: () => const Padding(
        padding: EdgeInsets.all(32),
        child: Center(child: CircularProgressIndicator()),
      ),
      error: (e, _) => GlassCard(child: Text('Gagal memuat jadwal: $e')),
      data: (items) {
        final visible =
            items
                .where((s) => _dayFilter == null || s.days.contains(_dayFilter))
                .toList()
              ..sort((a, b) => a.timeHhmm.compareTo(b.timeHhmm));
        if (visible.isEmpty) {
          return GlassCard(
            child: Text(
              _dayFilter == null
                  ? 'Belum ada jadwal ganti air. Tambahkan lewat tombol di atas.'
                  : 'Tidak ada jadwal ganti air pada hari $_dayFilter.',
              style: theme.textTheme.bodySmall,
            ),
          );
        }
        return Column(
          children: [
            for (final s in visible)
              Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: _ScheduleTile(
                  time: s.timeHhmm,
                  title: s.label,
                  subtitle:
                      'Ganti ${s.targetChangePercent.toStringAsFixed(0)}% → '
                      'target ${s.targetLevelPercent.toStringAsFixed(0)}% • '
                      '${s.days.isEmpty ? 'setiap hari' : s.days.join(', ')}',
                  enabled: s.enabled,
                  onToggle: () => _toggleWater(s),
                  onEdit: () => _openForm(water: s),
                  onDelete: () => _deleteWater(s),
                ),
              ),
          ],
        );
      },
    );
  }
}

/// Pil hari (filter mingguan).
class _DayPill extends StatelessWidget {
  const _DayPill({
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return GestureDetector(
      onTap: onTap,
      child: Container(
        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 6),
        decoration: BoxDecoration(
          color: selected
              ? theme.colorScheme.primaryContainer
              : theme.colorScheme.surfaceContainerHighest,
          borderRadius: BorderRadius.circular(999),
          border: Border.all(
            color: selected
                ? theme.colorScheme.primary
                : theme.colorScheme.outlineVariant,
          ),
        ),
        child: Text(
          label,
          style: theme.textTheme.labelMedium?.copyWith(
            color: selected
                ? theme.colorScheme.onPrimaryContainer
                : theme.colorScheme.onSurfaceVariant,
          ),
        ),
      ),
    );
  }
}

/// Satu baris jadwal: waktu, judul, detail, badge, menu aksi.
class _ScheduleTile extends StatelessWidget {
  const _ScheduleTile({
    required this.time,
    required this.title,
    required this.subtitle,
    required this.enabled,
    required this.onToggle,
    required this.onEdit,
    required this.onDelete,
  });

  final String time;
  final String title;
  final String subtitle;
  final bool enabled;
  final VoidCallback onToggle;
  final VoidCallback onEdit;
  final VoidCallback onDelete;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return GlassCard(
      padding: const EdgeInsets.fromLTRB(14, 10, 6, 12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              SizedBox(
                width: 52,
                child: Text(
                  time,
                  style: theme.textTheme.titleMedium?.copyWith(
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
              const SizedBox(width: 8),
              Expanded(
                child: Text(
                  title,
                  style: theme.textTheme.titleSmall,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              PopupMenuButton<String>(
                onSelected: (v) => switch (v) {
                  'toggle' => onToggle(),
                  'edit' => onEdit(),
                  _ => onDelete(),
                },
                itemBuilder: (_) => [
                  PopupMenuItem(
                    value: 'toggle',
                    child: Text(enabled ? 'Nonaktifkan' : 'Aktifkan'),
                  ),
                  const PopupMenuItem(value: 'edit', child: Text('Ubah')),
                  PopupMenuItem(
                    value: 'delete',
                    child: Text(
                      'Hapus',
                      style: TextStyle(color: theme.colorScheme.error),
                    ),
                  ),
                ],
              ),
            ],
          ),
          Padding(
            padding: const EdgeInsets.only(left: 60),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    subtitle,
                    style: theme.textTheme.bodySmall,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                const SizedBox(width: 8),
                StatusBadge(
                  label: enabled ? 'Aktif' : 'Off',
                  tone: enabled ? StatusTone.success : StatusTone.neutral,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// Form tambah/ubah jadwal dalam bottom sheet.
class _ScheduleForm extends ConsumerStatefulWidget {
  const _ScheduleForm({
    required this.feedingTab,
    this.existingFeeding,
    this.existingWater,
  });

  final bool feedingTab;
  final FeedingSchedule? existingFeeding;
  final WaterChangeSchedule? existingWater;

  @override
  ConsumerState<_ScheduleForm> createState() => _ScheduleFormState();
}

class _ScheduleFormState extends ConsumerState<_ScheduleForm> {
  late final TextEditingController _label;
  late final TextEditingController _grams;
  late final TextEditingController _pct;
  late final TextEditingController _target;
  late TimeOfDay _time;
  late String _portion;
  late final Set<String> _days;
  bool _busy = false;
  String? _error;

  FeedingSchedule? get _f => widget.existingFeeding;
  WaterChangeSchedule? get _w => widget.existingWater;

  @override
  void initState() {
    super.initState();
    _label = TextEditingController(
      text: _f?.label ?? _w?.label ?? 'Jadwal Baru',
    );
    _grams = TextEditingController(
      text: (_f?.portionGrams ?? 3.5).toStringAsFixed(1),
    );
    _pct = TextEditingController(
      text: (_w?.targetChangePercent ?? 25).toStringAsFixed(0),
    );
    _target = TextEditingController(
      text: (_w?.targetLevelPercent ?? 88).toStringAsFixed(0),
    );
    final hhmm = _f?.timeHhmm ?? _w?.timeHhmm ?? '08:30';
    final parts = hhmm.split(':');
    _time = TimeOfDay(
      hour: int.tryParse(parts[0]) ?? 8,
      minute: int.tryParse(parts.length > 1 ? parts[1] : '0') ?? 0,
    );
    _portion = _f?.portionSize ?? 'sedang';
    _days = {...?_f?.days, ...?_w?.days};
    if (_days.isEmpty) _days.addAll(kScheduleDays);
  }

  @override
  void dispose() {
    _label.dispose();
    _grams.dispose();
    _pct.dispose();
    _target.dispose();
    super.dispose();
  }

  String get _timeHhmm =>
      '${_time.hour.toString().padLeft(2, '0')}:${_time.minute.toString().padLeft(2, '0')}';

  Future<void> _pickTime() async {
    final picked = await showTimePicker(context: context, initialTime: _time);
    if (picked != null) setState(() => _time = picked);
  }

  Future<void> _save() async {
    if (_busy) return;
    final label = _label.text.trim();
    if (label.isEmpty) {
      setState(() => _error = 'Label jadwal wajib diisi.');
      return;
    }

    double? number(TextEditingController c) => double.tryParse(c.text.trim());

    if (widget.feedingTab) {
      final grams = number(_grams);
      if (grams == null || grams < 0.5 || grams > 50) {
        setState(() => _error = 'Gram harus0,5–50.');
        return;
      }
    } else {
      final pct = number(_pct);
      final target = number(_target);
      if (pct == null || pct < 5 || pct > 50) {
        setState(() => _error = 'Target pergantian harus5–50%.');
        return;
      }
      if (target == null || target < 55 || target > 95) {
        setState(() => _error = 'Target level akhir harus55–95%.');
        return;
      }
    }

    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      final api = ref.read(aquasenseApiProvider);
      if (widget.feedingTab) {
        final grams = number(_grams)!;
        if (_f == null) {
          await api.createFeedingSchedule(
            label: label,
            timeHhmm: _timeHhmm,
            days: _days.toList(),
            portionSize: _portion,
            portionGrams: grams,
          );
        } else {
          await api.updateFeedingSchedule(
            _f!.id,
            label: label,
            timeHhmm: _timeHhmm,
            days: _days.toList(),
            portionSize: _portion,
            portionGrams: grams,
          );
        }
        ref.invalidate(feedingSchedulesProvider);
      } else {
        final pct = number(_pct)!;
        final target = number(_target)!;
        if (_w == null) {
          await api.createWaterChangeSchedule(
            label: label,
            timeHhmm: _timeHhmm,
            days: _days.toList(),
            targetChangePercent: pct,
            targetLevelPercent: target,
          );
        } else {
          await api.updateWaterChangeSchedule(
            _w!.id,
            label: label,
            timeHhmm: _timeHhmm,
            days: _days.toList(),
            targetChangePercent: pct,
            targetLevelPercent: target,
          );
        }
        ref.invalidate(waterSchedulesProvider);
      }
      if (mounted) Navigator.of(context).pop(true);
    } on ApiFailure catch (e) {
      if (mounted) setState(() => _error = e.message);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final editing = _f != null || _w != null;
    final title = switch ((widget.feedingTab, editing)) {
      (true, false) => 'Tambah Jadwal Pakan',
      (true, true) => 'Ubah Jadwal Pakan',
      (false, false) => 'Tambah Jadwal Air',
      _ => 'Ubah Jadwal Air',
    };

    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Container(
        decoration: BoxDecoration(
          color: theme.colorScheme.surfaceContainerHigh,
          borderRadius: const BorderRadius.vertical(top: Radius.circular(28)),
        ),
        padding: const EdgeInsets.fromLTRB(20, 12, 20, 24),
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Center(
                child: Container(
                  width: 36,
                  height: 4,
                  decoration: BoxDecoration(
                    color: theme.colorScheme.outlineVariant,
                    borderRadius: BorderRadius.circular(999),
                  ),
                ),
              ),
              const SizedBox(height: 14),
              Row(
                mainAxisAlignment: MainAxisAlignment.spaceBetween,
                children: [
                  Text(title, style: theme.textTheme.titleLarge),
                  IconButton(
                    icon: const Icon(Icons.close),
                    onPressed: () => Navigator.of(context).pop(false),
                  ),
                ],
              ),
              const SizedBox(height: 8),
              TextField(
                controller: _label,
                decoration: const InputDecoration(labelText: 'Label jadwal'),
              ),
              const SizedBox(height: 12),
              InkWell(
                onTap: _pickTime,
                borderRadius: BorderRadius.circular(14),
                child: InputDecorator(
                  decoration: InputDecoration(
                    labelText: 'Waktu',
                    suffixIcon: const Icon(Icons.schedule),
                  ),
                  child: Text(_timeHhmm, style: theme.textTheme.bodyLarge),
                ),
              ),
              const SizedBox(height: 12),
              if (widget.feedingTab) ...[
                DropdownButtonFormField<String>(
                  initialValue: _portion,
                  decoration: const InputDecoration(labelText: 'Ukuran porsi'),
                  items: const [
                    DropdownMenuItem(value: 'kecil', child: Text('Kecil')),
                    DropdownMenuItem(value: 'sedang', child: Text('Sedang')),
                    DropdownMenuItem(value: 'besar', child: Text('Besar')),
                  ],
                  onChanged: (v) => setState(() => _portion = v ?? 'sedang'),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _grams,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: const InputDecoration(labelText: 'Gram (0,5–50)'),
                ),
              ] else ...[
                TextField(
                  controller: _pct,
                  keyboardType: TextInputType.number,
                  decoration: const InputDecoration(
                    labelText: 'Target pergantian air (%):5–50',
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _target,
                  keyboardType: TextInputType.number,
                  decoration: const InputDecoration(
                    labelText: 'Target level akhir (%):55–95',
                  ),
                ),
              ],
              const SizedBox(height: 16),
              Text('Pengulangan hari', style: theme.textTheme.labelMedium),
              const SizedBox(height: 8),
              Wrap(
                spacing: 8,
                runSpacing: 8,
                children: [
                  for (final day in kScheduleDays)
                    FilterChip(
                      label: Text(day),
                      selected: _days.contains(day),
                      onSelected: (v) => setState(() {
                        if (v) {
                          _days.add(day);
                        } else {
                          _days.remove(day);
                        }
                      }),
                    ),
                ],
              ),
              Text(
                'Kosong = berjalan setiap hari.',
                style: theme.textTheme.labelSmall?.copyWith(
                  color: theme.colorScheme.onSurfaceVariant,
                ),
              ),
              if (_error != null) ...[
                const SizedBox(height: 12),
                Text(
                  _error!,
                  style: theme.textTheme.bodySmall?.copyWith(
                    color: theme.colorScheme.error,
                  ),
                ),
              ],
              const SizedBox(height: 18),
              AppButton(
                label: 'Simpan Jadwal',
                variant: AppButtonVariant.primary,
                expand: true,
                onPressed: _busy ? null : _save,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
