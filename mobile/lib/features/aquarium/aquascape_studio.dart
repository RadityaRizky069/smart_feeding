import 'dart:ui' show ImageFilter;

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/theme/app_tokens.dart';
import '../../core/utils/command_id.dart';
import '../../models/aquascape.dart';
import '../realtime/realtime_providers.dart';
import 'aquascape_painter.dart';

const _kMaxHistory = 40;

class AquascapeStudioState {
  const AquascapeStudioState({
    this.editMode = false,
    this.libraryOpen = false,
    this.activeCategory = 'rocks',
    this.draftObjects = const [],
    this.selectedId,
    this.undoStack = const [],
    this.redoStack = const [],
    this.saving = false,
    this.hasUnsaved = false,
    this.tapIndex = 0,
  });

  final bool editMode;
  final bool libraryOpen;
  final String activeCategory;
  final List<AquascapeObject> draftObjects;
  final String? selectedId;
  final List<List<AquascapeObject>> undoStack;
  final List<List<AquascapeObject>> redoStack;
  final bool saving;
  final bool hasUnsaved;
  final int tapIndex;

  AquascapeObject? get selectedObject {
    if (selectedId == null) return null;
    for (final o in draftObjects) {
      if (o.id == selectedId) return o;
    }
    return null;
  }

  bool get canUndo => undoStack.isNotEmpty;
  bool get canRedo => redoStack.isNotEmpty;

  AquascapeStudioState copyWith({
    bool? editMode,
    bool? libraryOpen,
    String? activeCategory,
    List<AquascapeObject>? draftObjects,
    Object? selectedId = _sentinel,
    List<List<AquascapeObject>>? undoStack,
    List<List<AquascapeObject>>? redoStack,
    bool? saving,
    bool? hasUnsaved,
    int? tapIndex,
  }) => AquascapeStudioState(
    editMode: editMode ?? this.editMode,
    libraryOpen: libraryOpen ?? this.libraryOpen,
    activeCategory: activeCategory ?? this.activeCategory,
    draftObjects: draftObjects ?? this.draftObjects,
    selectedId: identical(selectedId, _sentinel)
        ? this.selectedId
        : selectedId as String?,
    undoStack: undoStack ?? this.undoStack,
    redoStack: redoStack ?? this.redoStack,
    saving: saving ?? this.saving,
    hasUnsaved: hasUnsaved ?? this.hasUnsaved,
    tapIndex: tapIndex ?? this.tapIndex,
  );
}

const _sentinel = Object();

class AquascapeStudioNotifier extends StateNotifier<AquascapeStudioState> {
  AquascapeStudioNotifier(this._ref) : super(const AquascapeStudioState());

  final Ref _ref;

  void enter() {
    final current = _ref.read(aquascapeObjectsProvider);
    state = AquascapeStudioState(
      editMode: true,
      libraryOpen: false,
      activeCategory: 'rocks',
      draftObjects: List<AquascapeObject>.from(current),
      selectedId: null,
      undoStack: const [],
      redoStack: const [],
      saving: false,
      hasUnsaved: false,
    );
  }

  void exitDiscard() {
    state = const AquascapeStudioState();
  }

  void toggleLibrary() =>
      state = state.copyWith(libraryOpen: !state.libraryOpen);

  void setCategory(String category) =>
      state = state.copyWith(activeCategory: category);

  void select(String? id) => state = state.copyWith(selectedId: id);

  void commitMutation(
    List<AquascapeObject> next, {
    String? selectedId,
    bool keepSelection = true,
  }) {
    final nextUndo = [...state.undoStack, state.draftObjects];
    if (nextUndo.length > _kMaxHistory) {
      nextUndo.removeAt(0);
    }
    state = state.copyWith(
      draftObjects: next,
      selectedId: keepSelection ? (selectedId ?? state.selectedId) : selectedId,
      undoStack: nextUndo,
      redoStack: const [],
      hasUnsaved: true,
    );
  }

  void undo() {
    if (state.undoStack.isEmpty) return;
    final undoCopy = List<List<AquascapeObject>>.from(state.undoStack);
    final prev = undoCopy.removeLast();
    final redoCopy = [...state.redoStack, state.draftObjects];
    if (redoCopy.length > _kMaxHistory) redoCopy.removeAt(0);

    final nextSel =
        state.selectedId != null && prev.any((o) => o.id == state.selectedId)
        ? state.selectedId
        : null;

    state = state.copyWith(
      draftObjects: prev,
      selectedId: nextSel,
      undoStack: undoCopy,
      redoStack: redoCopy,
      hasUnsaved: true,
    );
  }

  void redo() {
    if (state.redoStack.isEmpty) return;
    final redoCopy = List<List<AquascapeObject>>.from(state.redoStack);
    final next = redoCopy.removeLast();
    final undoCopy = [...state.undoStack, state.draftObjects];
    if (undoCopy.length > _kMaxHistory) undoCopy.removeAt(0);

    String? nextSel = state.selectedId;
    if (nextSel != null && !next.any((o) => o.id == nextSel)) {
      nextSel = null;
    } else if (nextSel == null) {
      for (var i = next.length - 1; i >= 0; i--) {
        if (!state.draftObjects.any((c) => c.id == next[i].id)) {
          nextSel = next[i].id;
          break;
        }
      }
    }

    state = state.copyWith(
      draftObjects: next,
      selectedId: nextSel,
      undoStack: undoCopy,
      redoStack: redoCopy,
      hasUnsaved: true,
    );
  }

  void addObject(String objectType) {
    if (state.draftObjects.length >= 60) return;
    final meta = catalogMetaOf(objectType);
    const spots = [0.50, 0.40, 0.60, 0.45, 0.56, 0.34, 0.66];
    final x = spots[state.tapIndex % spots.length];
    final id = 'aq-${newCommandId()}';
    final obj = AquascapeObject(
      id: id,
      objectType: meta.objectType,
      category: meta.category,
      x: x,
      y: meta.defaultY,
      scale: 1.0,
      rotation: 0.0,
      layer: meta.defaultLayer,
      flipX: false,
    );
    state = state.copyWith(tapIndex: state.tapIndex + 1);
    commitMutation([...state.draftObjects, obj], selectedId: id);
  }

  void _mutateSelected(AquascapeObject Function(AquascapeObject) fn) {
    final sel = state.selectedId;
    if (sel == null) return;
    final idx = state.draftObjects.indexWhere((o) => o.id == sel);
    if (idx == -1) return;
    final list = List<AquascapeObject>.from(state.draftObjects);
    list[idx] = fn(list[idx]);
    commitMutation(list);
  }

  void rotateSelected(double deltaDeg) {
    _mutateSelected((o) {
      var d = ((o.rotation + deltaDeg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;
      if (d <= -180.0) d = 180.0;
      return o.copyWith(rotation: d);
    });
  }

  void scaleSelected(double delta) {
    _mutateSelected(
      (o) => o.copyWith(scale: (o.scale + delta).clamp(0.45, 2.0)),
    );
  }

  void cycleLayerSelected() {
    _mutateSelected((o) => o.copyWith(layer: nextLayerOf(o.layer)));
  }

  void flipSelected() {
    _mutateSelected((o) => o.copyWith(flipX: !o.flipX));
  }

  void duplicateSelected() {
    final src = state.selectedObject;
    if (src == null || state.draftObjects.length >= 60) return;
    final dupId = 'aq-${newCommandId()}';
    final nextX = src.x + 0.055 <= 0.93
        ? src.x + 0.055
        : (src.x - 0.055).clamp(0.07, 0.93);
    final dup = src.copyWith(id: dupId, x: nextX);
    commitMutation([...state.draftObjects, dup], selectedId: dupId);
  }

  void deleteSelected() {
    final sel = state.selectedId;
    if (sel == null) return;
    final next = state.draftObjects.where((o) => o.id != sel).toList();
    if (next.length != state.draftObjects.length) {
      commitMutation(next, selectedId: null, keepSelection: false);
    }
  }

  Future<String?> save() async {
    if (state.saving) return null;
    state = state.copyWith(saving: true);
    try {
      final saved = await _ref
          .read(aquasenseApiProvider)
          .saveAquascape(state.draftObjects);
      _ref.read(aquascapeObjectsProvider.notifier).state = saved.objects;
      _ref.read(aquascapeLoadedProvider.notifier).state = true;
      state = state.copyWith(
        draftObjects: saved.objects,
        saving: false,
        hasUnsaved: false,
      );
      _ref.read(toastProvider.notifier).state = const AppToast(
        kind: ToastKind.success,
        title: 'Aquascape Studio',
        body: 'Susunan akuarium berhasil disimpan.',
      );
      return null;
    } on ApiFailure catch (e) {
      state = state.copyWith(saving: false);
      return e.message;
    } catch (e) {
      state = state.copyWith(saving: false);
      return 'Gagal menyimpan aquascape: $e';
    }
  }
}

final aquascapeStudioProvider =
    StateNotifierProvider<AquascapeStudioNotifier, AquascapeStudioState>(
      (ref) => AquascapeStudioNotifier(ref),
    );

/// Panel kontrol mengambang Neutral Liquid Glass untuk Aquascape Studio —
/// identik dengan `.studio-dock` di mobile web 390px.
class AquascapeStudioDock extends ConsumerWidget {
  const AquascapeStudioDock({super.key, this.onError});

  final ValueChanged<String>? onError;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final studio = ref.watch(aquascapeStudioProvider);
    final ctrl = ref.read(aquascapeStudioProvider.notifier);
    final sel = studio.selectedObject;
    final hasSel = sel != null;
    final selName = hasSel
        ? catalogMetaOf(sel.objectType).label
        : 'Ketuk objek di akuarium untuk mengedit';
    final layerText = hasSel
        ? 'Lapisan: ${layerLabelId(sel.layer)}'
        : 'Lapisan';

    return ClipRRect(
      borderRadius: const BorderRadius.vertical(bottom: Radius.circular(24)),
      child: BackdropFilter(
        filter: ImageFilter.blur(sigmaX: 26, sigmaY: 26),
        child: Container(
          padding: const EdgeInsets.fromLTRB(12, 12, 12, 14),
          decoration: const BoxDecoration(
            color: Color(0xA60F1316),
            border: Border(top: BorderSide(color: Color(0x1FFFFFFF))),
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              // ── Floating Compact Toolbar ──
              Container(
                padding: const EdgeInsets.all(8),
                decoration: BoxDecoration(
                  color: const Color(0x0EFFFFFF),
                  borderRadius: BorderRadius.circular(18),
                  border: Border.all(color: const Color(0x1FFFFFFF)),
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    // Baris 1: Objek, Undo, Redo | Batal/Selesai, Simpan
                    Wrap(
                      spacing: 6,
                      runSpacing: 8,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      children: [
                        _StudioBtn(
                          icon: Icons.add_rounded,
                          label: 'Objek',
                          active: studio.libraryOpen,
                          onTap: ctrl.toggleLibrary,
                        ),
                        _StudioBtn(
                          icon: Icons.undo_rounded,
                          tooltip: 'Undo',
                          enabled: studio.canUndo,
                          onTap: ctrl.undo,
                        ),
                        _StudioBtn(
                          icon: Icons.redo_rounded,
                          tooltip: 'Redo',
                          enabled: studio.canRedo,
                          onTap: ctrl.redo,
                        ),
                        _StudioBtn(
                          icon: Icons.close_rounded,
                          label: studio.hasUnsaved ? 'Batal' : 'Selesai',
                          onTap: ctrl.exitDiscard,
                        ),
                        _StudioBtn(
                          icon: Icons.check_rounded,
                          label: studio.saving ? 'Menyimpan…' : 'Simpan',
                          primary: true,
                          enabled: !studio.saving,
                          onTap: () async {
                            final err = await ctrl.save();
                            if (err != null) onError?.call(err);
                          },
                        ),
                      ],
                    ),
                    const SizedBox(height: 8),
                    Padding(
                      padding: const EdgeInsets.symmetric(horizontal: 2),
                      child: Text(
                        selName,
                        style: const TextStyle(
                          fontSize: 12.2,
                          fontWeight: FontWeight.w500,
                          color: AppTokens.textSecondaryDark,
                        ),
                      ),
                    ),
                    const SizedBox(height: 8),
                    // Baris 2: Transform Controls objek terpilih
                    Wrap(
                      spacing: 6,
                      runSpacing: 6,
                      children: [
                        _StudioBtn(
                          icon: Icons.rotate_left_rounded,
                          tooltip: 'Putar kiri 15°',
                          enabled: hasSel,
                          onTap: () => ctrl.rotateSelected(-15),
                        ),
                        _StudioBtn(
                          icon: Icons.rotate_right_rounded,
                          tooltip: 'Putar kanan 15°',
                          enabled: hasSel,
                          onTap: () => ctrl.rotateSelected(15),
                        ),
                        _StudioBtn(
                          icon: Icons.remove_rounded,
                          tooltip: 'Perkecil',
                          enabled: hasSel,
                          onTap: () => ctrl.scaleSelected(-0.12),
                        ),
                        _StudioBtn(
                          icon: Icons.add_rounded,
                          tooltip: 'Perbesar',
                          enabled: hasSel,
                          onTap: () => ctrl.scaleSelected(0.12),
                        ),
                        _StudioBtn(
                          icon: Icons.layers_outlined,
                          label: layerText,
                          enabled: hasSel,
                          onTap: ctrl.cycleLayerSelected,
                        ),
                        _StudioBtn(
                          icon: Icons.flip_rounded,
                          tooltip: 'Balik horizontal',
                          enabled: hasSel,
                          onTap: ctrl.flipSelected,
                        ),
                        _StudioBtn(
                          icon: Icons.copy_rounded,
                          tooltip: 'Duplikat',
                          enabled: hasSel,
                          onTap: ctrl.duplicateSelected,
                        ),
                        _StudioBtn(
                          icon: Icons.delete_outline_rounded,
                          tooltip: 'Hapus',
                          danger: true,
                          enabled: hasSel,
                          onTap: ctrl.deleteSelected,
                        ),
                      ],
                    ),
                  ],
                ),
              ),

              // ── Collapsible Object Library Drawer ──
              if (studio.libraryOpen) ...[
                const SizedBox(height: 10),
                Container(
                  padding: const EdgeInsets.all(12),
                  decoration: BoxDecoration(
                    color: const Color(0x0BFFFFFF),
                    borderRadius: BorderRadius.circular(18),
                    border: Border.all(color: const Color(0x1CFFFFFF)),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Wrap(
                        spacing: 6,
                        runSpacing: 6,
                        children: [
                          for (final (catId, catLabel) in kAquascapeCategories)
                            _CategoryPill(
                              label: catLabel,
                              active: studio.activeCategory == catId,
                              onTap: () => ctrl.setCategory(catId),
                            ),
                        ],
                      ),
                      const SizedBox(height: 8),
                      Text(
                        studio.activeCategory == 'coral'
                            ? 'Ornamen dekoratif aman untuk akuarium air tawar • Ketuk untuk menambahkan'
                            : 'Ketuk dekorasi untuk menempatkan di akuarium, lalu geser langsung',
                        style: const TextStyle(
                          fontSize: 11.8,
                          color: AppTokens.textMutedDark,
                        ),
                      ),
                      const SizedBox(height: 10),
                      GridView.count(
                        crossAxisCount: 2,
                        shrinkWrap: true,
                        physics: const NeverScrollableScrollPhysics(),
                        mainAxisSpacing: 8,
                        crossAxisSpacing: 8,
                        childAspectRatio: 1.52,
                        children: [
                          for (final item in kAquascapeCatalog.where(
                            (i) => i.category == studio.activeCategory,
                          ))
                            _LibraryItemCard(
                              item: item,
                              onTap: () => ctrl.addObject(item.objectType),
                            ),
                        ],
                      ),
                    ],
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
    );
  }
}

class _StudioBtn extends StatelessWidget {
  const _StudioBtn({
    required this.icon,
    this.label,
    this.tooltip,
    this.active = false,
    this.primary = false,
    this.danger = false,
    this.enabled = true,
    required this.onTap,
  });

  final IconData icon;
  final String? label;
  final String? tooltip;
  final bool active;
  final bool primary;
  final bool danger;
  final bool enabled;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final bg = primary
        ? const Color(0x33FFFFFF)
        : active
        ? const Color(0x2BFFFFFF)
        : danger && enabled
        ? const Color(0x1FF79A9A)
        : const Color(0x10FFFFFF);

    final border = primary
        ? const Color(0x57FFFFFF)
        : active
        ? const Color(0x52FFFFFF)
        : danger && enabled
        ? const Color(0x47F79A9A)
        : const Color(0x1CFFFFFF);

    final fg = danger && enabled
        ? AppTokens.dangerDark
        : const Color(0xF0FFFFFF);

    final child = Opacity(
      opacity: enabled ? 1.0 : 0.34,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: enabled ? onTap : null,
          borderRadius: BorderRadius.circular(12),
          child: Container(
            height: 38,
            padding: EdgeInsets.symmetric(horizontal: label == null ? 10 : 12),
            decoration: BoxDecoration(
              color: bg,
              borderRadius: BorderRadius.circular(12),
              border: Border.all(color: border),
            ),
            child: Row(
              mainAxisSize: MainAxisSize.min,
              children: [
                Icon(icon, size: 16, color: fg),
                if (label != null) ...[
                  const SizedBox(width: 6),
                  Text(
                    label!,
                    style: TextStyle(
                      fontSize: 12.6,
                      fontWeight: FontWeight.w500,
                      color: fg,
                    ),
                  ),
                ],
              ],
            ),
          ),
        ),
      ),
    );

    return tooltip == null ? child : Tooltip(message: tooltip!, child: child);
  }
}

class _CategoryPill extends StatelessWidget {
  const _CategoryPill({
    required this.label,
    required this.active,
    required this.onTap,
  });

  final String label;
  final bool active;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return GestureDetector(
      onTap: onTap,
      child: AnimatedContainer(
        duration: AppTokens.durationIn,
        curve: AppTokens.easeFluid,
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 7),
        decoration: BoxDecoration(
          color: active ? const Color(0x2BFFFFFF) : const Color(0x0AFFFFFF),
          borderRadius: BorderRadius.circular(AppTokens.radiusPill),
          border: Border.all(
            color: active ? const Color(0x4DFFFFFF) : const Color(0x14FFFFFF),
          ),
        ),
        child: Text(
          label,
          style: TextStyle(
            fontSize: 12.2,
            fontWeight: FontWeight.w500,
            color: active ? Colors.white : AppTokens.textSecondaryDark,
          ),
        ),
      ),
    );
  }
}

class _LibraryItemCard extends StatelessWidget {
  const _LibraryItemCard({required this.item, required this.onTap});

  final AquascapeCatalogItem item;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    return Material(
      color: Colors.transparent,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(15),
        child: Container(
          padding: const EdgeInsets.fromLTRB(8, 7, 8, 8),
          decoration: BoxDecoration(
            color: const Color(0x0CFFFFFF),
            borderRadius: BorderRadius.circular(15),
            border: Border.all(color: const Color(0x17FFFFFF)),
          ),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Expanded(
                child: Container(
                  width: double.infinity,
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(10),
                    gradient: const RadialGradient(
                      center: Alignment(0, 0.2),
                      radius: 0.9,
                      colors: [Color(0x6B1E3E44), Color(0x610A1216)],
                    ),
                    border: Border.all(color: const Color(0x0FFFFFFF)),
                  ),
                  child: Center(
                    child: AquascapeThumb(objectType: item.objectType),
                  ),
                ),
              ),
              const SizedBox(height: 5),
              Text(
                item.label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: const TextStyle(
                  fontSize: 11.6,
                  fontWeight: FontWeight.w500,
                  color: AppTokens.textSecondaryDark,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
