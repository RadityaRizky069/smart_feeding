import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';
import '../../models/aquascape.dart';
import 'aquascape_painter.dart';

class _Fish {
  _Fish({
    required this.species,
    required this.x,
    required this.y,
    required this.z,
    required this.vx,
    required this.vy,
    required this.baseSpeed,
    required this.size,
    required this.phase,
    required this.turnFlip,
    required this.targetX,
    required this.targetY,
    required this.retargetIn,
    required this.schoolId,
  });

  final String species; // neon | rasbora | guppy
  double x, y;
  final double z;
  double vx, vy;
  final double baseSpeed;
  final double size;
  double phase;
  double turnFlip;
  double targetX, targetY;
  double retargetIn;
  final int schoolId;
}

class _Particle {
  _Particle(this.nx, this.ny, this.r, this.vx, this.vy, this.alpha, this.phase);
  double nx, ny;
  final double r, vx, vy, alpha, phase;
}

class _Bubble {
  _Bubble(this.originX, this.nx, this.ny, this.r, this.vy, this.wobble);
  final double originX, r, vy, wobble;
  double nx, ny;
}

class _Pellet {
  _Pellet(this.nx, this.ny, this.vx, this.vy, this.r, this.life);
  double nx, ny, life;
  final double vx, vy, r;
}

class _Obstacle {
  const _Obstacle(this.nx, this.ny, this.rx, this.ry);
  final double nx, ny, rx, ry;
}

enum _EditGestureMode { drag, rotate, resize }

/// Visualisasi Aquascape Tropis Air Tawar 60 FPS — port 1:1 dari
/// `public/assets/aquarium-engine.js` dengan 6 ikan tropis, 3 lapisan objek,
/// obstacle avoidance dinamis, serta manipulasi sentuh langsung untuk Studio.
class AquariumCanvas extends StatefulWidget {
  const AquariumCanvas({
    super.key,
    required this.waterLevel,
    required this.objects,
    this.feedingActive = false,
    this.reduceMotion = false,
    this.compact = false,
    this.editMode = false,
    this.selectedId,
    this.onSelect,
    this.onCommit,
  });

  final double waterLevel;
  final List<AquascapeObject> objects;
  final bool feedingActive;
  final bool reduceMotion;
  final bool compact;
  final bool editMode;
  final String? selectedId;
  final ValueChanged<String?>? onSelect;
  final void Function(List<AquascapeObject> objects, String? selectedId)?
  onCommit;

  @override
  State<AquariumCanvas> createState() => _AquariumCanvasState();
}

class _AquariumCanvasState extends State<AquariumCanvas>
    with SingleTickerProviderStateMixin {
  late final AnimationController _ticker;
  final math.Random _rng = math.Random(202605);

  double _time = 12.4;
  int _lastMicros = 0;
  double _waterLevel = 86.5;

  late List<_Fish> _fish;
  late List<_Particle> _particles;
  late List<_Bubble> _bubbles;
  final List<_Pellet> _pellets = [];
  List<_Obstacle> _obstacles = const [];

  // Working copy saat drag/rotate/resize berlangsung agar tidak rebuild Riverpod tiap frame
  List<AquascapeObject>? _liveObjects;
  _EditGestureMode? _gestureMode;
  String? _gestureObjId;
  Offset _dragOffsetNorm = Offset.zero;
  double _startAngle = 0;
  double _startRotation = 0;
  double _startDist = 1;
  double _startScale = 1;
  bool _gestureChanged = false;
  bool _snapActive = false;
  Size _lastSize = const Size(360, 225);

  List<AquascapeObject> get _activeObjects => _liveObjects ?? widget.objects;

  @override
  void initState() {
    super.initState();
    _waterLevel = widget.waterLevel.clamp(20.0, 98.0);
    _initScene();
    _rebuildObstacles(widget.objects);

    _ticker = AnimationController(
      vsync: this,
      duration: const Duration(seconds: 60),
    )..addListener(_onTick);

    if (!widget.reduceMotion) {
      _lastMicros = DateTime.now().microsecondsSinceEpoch;
      _ticker.repeat();
    }
  }

  @override
  void didUpdateWidget(covariant AquariumCanvas oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (widget.objects != oldWidget.objects && _gestureMode == null) {
      _liveObjects = null;
      _rebuildObstacles(widget.objects);
    }
    if (!widget.editMode && oldWidget.editMode) {
      _gestureMode = null;
      _liveObjects = null;
      _snapActive = false;
    }
    if (widget.reduceMotion != oldWidget.reduceMotion) {
      if (widget.reduceMotion) {
        _ticker.stop();
      } else {
        _lastMicros = DateTime.now().microsecondsSinceEpoch;
        _ticker.repeat();
      }
    }
  }

  @override
  void dispose() {
    _ticker.dispose();
    super.dispose();
  }

  void _initScene() {
    _fish = [
      _Fish(species: 'neon', x: 0.44, y: 0.42, z: 1.04, vx: 0.048, vy: -0.005, baseSpeed: 0.048, size: 27, phase: 0.2, turnFlip: 1, targetX: 0.72, targetY: 0.40, retargetIn: 3.2, schoolId: 1),
      _Fish(species: 'neon', x: 0.38, y: 0.48, z: 0.94, vx: 0.044, vy: 0.004, baseSpeed: 0.045, size: 25, phase: 1.9, turnFlip: 1, targetX: 0.68, targetY: 0.47, retargetIn: 4.1, schoolId: 1),
      _Fish(species: 'neon', x: 0.49, y: 0.36, z: 0.80, vx: 0.041, vy: 0.002, baseSpeed: 0.042, size: 23, phase: 3.4, turnFlip: 1, targetX: 0.74, targetY: 0.35, retargetIn: 2.7, schoolId: 1),
      _Fish(species: 'rasbora', x: 0.66, y: 0.54, z: 1.08, vx: -0.036, vy: -0.004, baseSpeed: 0.036, size: 32, phase: 0.8, turnFlip: -1, targetX: 0.34, targetY: 0.36, retargetIn: 4.8, schoolId: 2),
      _Fish(species: 'rasbora', x: 0.73, y: 0.47, z: 0.84, vx: -0.032, vy: 0.003, baseSpeed: 0.033, size: 28, phase: 2.6, turnFlip: -1, targetX: 0.42, targetY: 0.44, retargetIn: 5.5, schoolId: 2),
      _Fish(species: 'guppy', x: 0.56, y: 0.30, z: 1.00, vx: 0.029, vy: 0.003, baseSpeed: 0.029, size: 30, phase: 4.5, turnFlip: 1, targetX: 0.76, targetY: 0.33, retargetIn: 4.2, schoolId: 0),
    ];

    _particles = List.generate(
      28,
      (_) => _Particle(
        _rng.nextDouble(),
        0.12 + _rng.nextDouble() * 0.76,
        0.7 + _rng.nextDouble() * 1.3,
        0.004 + _rng.nextDouble() * 0.007,
        (_rng.nextDouble() - 0.5) * 0.003,
        0.14 + _rng.nextDouble() * 0.24,
        _rng.nextDouble() * math.pi * 2,
      ),
    );

    _bubbles = List.generate(12, (i) {
      final rightSide = i % 3 == 0;
      final ox = rightSide
          ? 0.84 + (_rng.nextDouble() - 0.5) * 0.05
          : 0.14 + (_rng.nextDouble() - 0.5) * 0.05;
      return _Bubble(
        ox,
        ox,
        0.16 + _rng.nextDouble() * 0.68,
        1.1 + _rng.nextDouble() * 2.2,
        0.038 + _rng.nextDouble() * 0.035,
        _rng.nextDouble() * math.pi * 2,
      );
    });
  }

  void _rebuildObstacles(List<AquascapeObject> objects) {
    final obs = <_Obstacle>[];
    for (final obj in objects) {
      final meta = catalogMetaOf(obj.objectType);
      if (!meta.solid) continue;
      final factor = obj.layer == 'background' ? 0.55 : 0.92;
      final rx = ((meta.rx * obj.scale) / 960.0 * factor).clamp(0.04, 0.20);
      final ry = ((meta.ry * obj.scale) / 540.0 * factor).clamp(0.04, 0.22);
      obs.add(_Obstacle(obj.x, obj.y, rx, ry));
    }
    _obstacles = obs;
  }

  double _surfaceYNorm() => 0.075 + ((100.0 - _waterLevel) / 100.0) * 0.62;

  bool _insideObstacle(double nx, double ny) {
    for (final ob in _obstacles) {
      final dx = (nx - ob.nx) / (ob.rx * 1.12);
      final dy = (ny - ob.ny) / (ob.ry * 1.12);
      if (dx * dx + dy * dy < 1.0) return true;
    }
    return false;
  }

  void _onTick() {
    final now = DateTime.now().microsecondsSinceEpoch;
    final rawDt = _lastMicros == 0 ? 0.016 : (now - _lastMicros) / 1000000.0;
    _lastMicros = now;
    final dt = rawDt.clamp(0.001, 0.05);

    _time += dt;
    final targetWl = widget.waterLevel.clamp(20.0, 98.0);
    _waterLevel += (targetWl - _waterLevel) * (dt * 2.2).clamp(0.0, 1.0);

    final surfY = _surfaceYNorm();
    final minY = surfY + 0.085;
    const maxY = 0.77;

    for (var i = 0; i < _fish.length; i++) {
      final f = _fish[i];
      f.retargetIn -= dt;

      if (f.retargetIn <= 0 ||
          math.sqrt(
                math.pow(f.targetX - f.x, 2) + math.pow(f.targetY - f.y, 2),
              ) <
              0.06) {
        f.retargetIn = 3.2 + _rng.nextDouble() * 4.2;
        var tx = 0.5;
        var ty = minY + 0.16;
        for (var tries = 0; tries < 6; tries++) {
          final cx = 0.13 + _rng.nextDouble() * 0.74;
          final cy =
              minY + _rng.nextDouble() * math.max(0.14, maxY - minY - 0.06);
          if (!_insideObstacle(cx, cy)) {
            tx = cx;
            ty = cy;
            break;
          }
        }
        f.targetX = tx;
        f.targetY = ty.clamp(minY, maxY);
      }

      var ax = (f.targetX - f.x) * 0.24;
      var ay = (f.targetY - f.y) * 0.28;

      if (f.schoolId == 1) {
        var cx = 0.0, cy = 0.0, cvx = 0.0, cvy = 0.0;
        var n = 0;
        for (var j = 0; j < _fish.length; j++) {
          if (i == j) continue;
          final o = _fish[j];
          final dx = o.x - f.x;
          final dy = o.y - f.y;
          final d = math.sqrt(dx * dx + dy * dy);
          if (d < 0.075 && d > 0.001) {
            ax -= (dx / d) * 0.085;
            ay -= (dy / d) * 0.085;
          }
          if (o.schoolId == 1 && d < 0.32) {
            cx += o.x;
            cy += o.y;
            cvx += o.vx;
            cvy += o.vy;
            n++;
          }
        }
        if (n > 0) {
          ax += ((cx / n) - f.x) * 0.14 + ((cvx / n) - f.vx) * 0.45;
          ay += ((cy / n) - f.y) * 0.14 + ((cvy / n) - f.vy) * 0.45;
        }
      } else {
        for (var j = 0; j < _fish.length; j++) {
          if (i == j) continue;
          final o = _fish[j];
          final dx = f.x - o.x;
          final dy = f.y - o.y;
          final d = math.sqrt(dx * dx + dy * dy);
          if (d < 0.09 && d > 0.001) {
            ax += (dx / d) * 0.06;
            ay += (dy / d) * 0.06;
          }
        }
      }

      for (final ob in _obstacles) {
        final dx = (f.x - ob.nx) / ob.rx;
        final dy = (f.y - ob.ny) / ob.ry;
        final d = math.sqrt(dx * dx + dy * dy);
        if (d < 1.28 && d > 0.01) {
          final push = (1.28 - d) * 0.28;
          ax += (dx / d) * push;
          ay += (dy / d) * push;
        }
      }

      if (f.x < 0.10) ax += (0.10 - f.x) * 1.4;
      if (f.x > 0.90) ax -= (f.x - 0.90) * 1.4;
      if (f.y < minY) ay += (minY - f.y) * 1.8;
      if (f.y > maxY) ay -= (f.y - maxY) * 1.6;
      ay += math.sin(_time * 1.1 + f.phase) * 0.006;

      f.vx += ax * dt;
      f.vy += ay * dt;

      final sp = math.max(0.001, math.sqrt(f.vx * f.vx + f.vy * f.vy));
      final desired =
          f.baseSpeed * (0.86 + 0.24 * math.sin(_time * 0.65 + f.phase));
      final nextSp = sp + (desired - sp) * (dt * 2.5).clamp(0.0, 1.0);
      f.vx = (f.vx / sp) * nextSp;
      f.vy = ((f.vy / sp) * nextSp).clamp(
        -f.baseSpeed * 0.42,
        f.baseSpeed * 0.42,
      );

      f.x = (f.x + f.vx * dt).clamp(0.07, 0.93);
      f.y = (f.y + f.vy * dt).clamp(surfY + 0.06, 0.81);

      final dirSign = f.vx >= 0 ? 1.0 : -1.0;
      f.turnFlip += (dirSign - f.turnFlip) * (dt * 5.2).clamp(0.0, 1.0);
      f.phase += dt * (5.8 + (nextSp / f.baseSpeed) * 4.4);
    }

    for (final p in _particles) {
      p.nx += p.vx * dt;
      p.ny += (p.vy + math.sin(_time * 0.7 + p.phase) * 0.0025) * dt;
      if (p.nx > 1.02) p.nx = -0.02;
      if (p.ny < surfY + 0.03) p.ny = 0.84;
      if (p.ny > 0.88) p.ny = surfY + 0.05;
    }

    for (final b in _bubbles) {
      b.ny -= b.vy * dt;
      b.nx = b.originX + math.sin(_time * 2.1 + b.wobble) * 0.011;
      if (b.ny < surfY + 0.015) {
        b.ny = 0.80 + _rng.nextDouble() * 0.08;
      }
    }

    if (widget.feedingActive &&
        _pellets.length < 18 &&
        _rng.nextDouble() < dt * 7) {
      _pellets.add(
        _Pellet(
          0.36 + _rng.nextDouble() * 0.28,
          surfY + 0.01,
          (_rng.nextDouble() - 0.5) * 0.015,
          0.055 + _rng.nextDouble() * 0.035,
          1.4 + _rng.nextDouble() * 1.1,
          1.0,
        ),
      );
    }
    for (var i = _pellets.length - 1; i >= 0; i--) {
      final g = _pellets[i];
      g.ny += g.vy * dt;
      g.nx += g.vx * dt;
      g.life -= dt * 0.18;
      if (g.ny > 0.86 || g.life <= 0) _pellets.removeAt(i);
    }

    if (mounted) setState(() {});
  }

  // ── Hit-testing & Touch Editing (Aquascape Studio) ─────────────────────

  ({Offset center, double rx, double ry, double haloR}) _metricsOf(
    AquascapeObject obj,
    Size size,
  ) {
    final meta = catalogMetaOf(obj.objectType);
    final baseScale = (size.width / 960.0).clamp(0.45, 1.3);
    final layerScale = obj.layer == 'background'
        ? 0.88
        : obj.layer == 'foreground'
        ? 1.06
        : 1.0;
    final finalScale = obj.scale * baseScale * layerScale;
    final cx = obj.x * size.width;
    final cy = obj.y * size.height;
    final rx = math.max(24.0, meta.rx * finalScale);
    final ry = math.max(20.0, meta.ry * finalScale);
    final haloR = math.max(
      26.0,
      math.min(math.max(rx, ry) * 1.06 + 8.0, math.min(size.width, size.height) * 0.34),
    );
    return (center: Offset(cx, cy), rx: rx, ry: ry, haloR: haloR);
  }

  ({Offset rot, Offset resize}) _handlesOf(AquascapeObject obj, Size size) {
    final m = _metricsOf(obj, size);
    final pad = m.haloR.clamp(28.0, 96.0);
    return (
      rot: Offset(
        m.center.dx.clamp(20.0, size.width - 20.0),
        (m.center.dy - pad - 12.0).clamp(20.0, size.height - 20.0),
      ),
      resize: Offset(
        (m.center.dx + pad + 12.0).clamp(20.0, size.width - 20.0),
        m.center.dy.clamp(20.0, size.height - 20.0),
      ),
    );
  }

  AquascapeObject? _hitTest(Offset pt, Size size) {
    final objs = _activeObjects;
    for (final layer in const ['foreground', 'midground', 'background']) {
      for (var i = objs.length - 1; i >= 0; i--) {
        final obj = objs[i];
        if (obj.layer != layer) continue;
        final m = _metricsOf(obj, size);
        final dx = pt.dx - m.center.dx;
        final dy = pt.dy - m.center.dy;
        final rad = -obj.rotation * math.pi / 180.0;
        final cos = math.cos(rad);
        final sin = math.sin(rad);
        final lx = dx * cos - dy * sin;
        final ly = dx * sin + dy * cos;
        final hitRx = math.max(28.0, m.rx);
        final hitRy = math.max(26.0, m.ry);
        final yShift = obj.objectType == 'vallisneria'
            ? -hitRy * 0.65
            : (obj.objectType == 'java_fern' || obj.objectType == 'fan_ornament')
            ? -hitRy * 0.4
            : 0.0;
        final nx = lx / hitRx;
        final ny = (ly - yShift) / hitRy;
        if (nx * nx + ny * ny <= 1.25) return obj;
      }
    }
    return null;
  }

  double _substrateSnapY(double nx) => 0.855 - math.sin(nx * math.pi) * 0.015;

  double _wrapDeg(double deg) {
    var d = ((deg + 180.0) % 360.0 + 360.0) % 360.0 - 180.0;
    if (d <= -180.0) d = 180.0;
    return d;
  }

  void _onTapUp(TapUpDetails details) {
    if (!widget.editMode) return;
    final hit = _hitTest(details.localPosition, _lastSize);
    widget.onSelect?.call(hit?.id);
  }

  void _onPanStart(DragStartDetails details) {
    if (!widget.editMode) return;
    final pt = details.localPosition;
    final objs = List<AquascapeObject>.from(widget.objects);
    final selId = widget.selectedId;

    if (selId != null) {
      final selIdx = objs.indexWhere((o) => o.id == selId);
      if (selIdx != -1) {
        final selObj = objs[selIdx];
        final h = _handlesOf(selObj, _lastSize);
        if ((pt - h.rot).distance <= 26) {
          final center = Offset(
            selObj.x * _lastSize.width,
            selObj.y * _lastSize.height,
          );
          _liveObjects = objs;
          _gestureMode = _EditGestureMode.rotate;
          _gestureObjId = selObj.id;
          _startAngle = math.atan2(pt.dy - center.dy, pt.dx - center.dx);
          _startRotation = selObj.rotation;
          _gestureChanged = false;
          return;
        }
        if ((pt - h.resize).distance <= 26) {
          final center = Offset(
            selObj.x * _lastSize.width,
            selObj.y * _lastSize.height,
          );
          _liveObjects = objs;
          _gestureMode = _EditGestureMode.resize;
          _gestureObjId = selObj.id;
          _startDist = math.max(18.0, (pt - center).distance);
          _startScale = selObj.scale;
          _gestureChanged = false;
          return;
        }
      }
    }

    final hit = _hitTest(pt, _lastSize);
    if (hit != null) {
      widget.onSelect?.call(hit.id);
      _liveObjects = objs;
      _gestureMode = _EditGestureMode.drag;
      _gestureObjId = hit.id;
      _dragOffsetNorm = Offset(
        hit.x - pt.dx / _lastSize.width,
        hit.y - pt.dy / _lastSize.height,
      );
      _gestureChanged = false;
    }
  }

  void _onPanUpdate(DragUpdateDetails details) {
    if (!widget.editMode || _gestureMode == null || _liveObjects == null) {
      return;
    }
    final idx = _liveObjects!.indexWhere((o) => o.id == _gestureObjId);
    if (idx == -1) return;

    final pt = details.localPosition;
    final obj = _liveObjects![idx];

    if (_gestureMode == _EditGestureMode.drag) {
      final surfMinY = _surfaceYNorm() + 0.065;
      final nx = (pt.dx / _lastSize.width + _dragOffsetNorm.dx).clamp(0.05, 0.95);
      var ny = (pt.dy / _lastSize.height + _dragOffsetNorm.dy).clamp(surfMinY, 0.93);
      final snapY = _substrateSnapY(nx);
      if ((ny - snapY).abs() < 0.024) {
        ny = ny + (snapY - ny) * 0.65;
        _snapActive = true;
      } else {
        _snapActive = false;
      }
      _liveObjects![idx] = obj.copyWith(x: nx, y: ny);
      _gestureChanged = true;
      _rebuildObstacles(_liveObjects!);
    } else if (_gestureMode == _EditGestureMode.rotate) {
      final center = Offset(obj.x * _lastSize.width, obj.y * _lastSize.height);
      final curAngle = math.atan2(pt.dy - center.dy, pt.dx - center.dx);
      final deltaDeg = (curAngle - _startAngle) * 180.0 / math.pi;
      var nextRot = _wrapDeg(_startRotation + deltaDeg);
      if (nextRot.abs() < 3.5) nextRot = 0;
      _liveObjects![idx] = obj.copyWith(rotation: nextRot.clamp(-180.0, 180.0));
      _gestureChanged = true;
    } else if (_gestureMode == _EditGestureMode.resize) {
      final center = Offset(obj.x * _lastSize.width, obj.y * _lastSize.height);
      final dist = math.max(16.0, (pt - center).distance);
      final nextScale = (_startScale * (dist / _startDist)).clamp(0.45, 2.0);
      _liveObjects![idx] = obj.copyWith(scale: nextScale);
      _gestureChanged = true;
      _rebuildObstacles(_liveObjects!);
    }
    setState(() {});
  }

  void _onPanEnd(DragEndDetails _) {
    if (_gestureMode == null) return;
    final committed = _liveObjects;
    final changed = _gestureChanged;
    final selId = _gestureObjId;
    _gestureMode = null;
    _gestureObjId = null;
    _snapActive = false;
    _liveObjects = null;
    _gestureChanged = false;

    if (changed && committed != null) {
      widget.onCommit?.call(committed, selId);
    }
    setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final aspect = widget.compact ? (16 / 9) : (16 / 10);

    return AspectRatio(
      aspectRatio: aspect,
      child: LayoutBuilder(
        builder: (context, constraints) {
          _lastSize = Size(constraints.maxWidth, constraints.maxHeight);
          final paint = CustomPaint(
            size: _lastSize,
            painter: _AquariumScenePainter(
              time: _time,
              waterLevel: _waterLevel,
              objects: _activeObjects,
              fish: _fish,
              particles: _particles,
              bubbles: _bubbles,
              pellets: _pellets,
              editMode: widget.editMode,
              selectedId: widget.selectedId,
              snapActive: _snapActive,
              activeGesture: _gestureMode,
              metricsOf: (obj) => _metricsOf(obj, _lastSize),
              handlesOf: (obj) => _handlesOf(obj, _lastSize),
            ),
          );

          if (!widget.editMode) return paint;

          return GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTapUp: _onTapUp,
            onPanStart: _onPanStart,
            onPanUpdate: _onPanUpdate,
            onPanEnd: _onPanEnd,
            child: paint,
          );
        },
      ),
    );
  }
}

class _AquariumScenePainter extends CustomPainter {
  const _AquariumScenePainter({
    required this.time,
    required this.waterLevel,
    required this.objects,
    required this.fish,
    required this.particles,
    required this.bubbles,
    required this.pellets,
    required this.editMode,
    required this.selectedId,
    required this.snapActive,
    required this.activeGesture,
    required this.metricsOf,
    required this.handlesOf,
  });

  final double time;
  final double waterLevel;
  final List<AquascapeObject> objects;
  final List<_Fish> fish;
  final List<_Particle> particles;
  final List<_Bubble> bubbles;
  final List<_Pellet> pellets;
  final bool editMode;
  final String? selectedId;
  final bool snapActive;
  final _EditGestureMode? activeGesture;
  final ({Offset center, double rx, double ry, double haloR}) Function(
    AquascapeObject,
  )
  metricsOf;
  final ({Offset rot, Offset resize}) Function(AquascapeObject) handlesOf;

  double _surfaceY(double h) => h * (0.075 + ((100.0 - waterLevel) / 100.0) * 0.62);

  @override
  void paint(Canvas canvas, Size size) {
    final w = size.width;
    final h = size.height;
    if (w < 10 || h < 10) return;
    final surfY = _surfaceY(h);

    // LAYER 1: Overhead rim mist
    final fullRect = Offset.zero & size;
    canvas.drawRect(
      fullRect,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [AppTokens.tankRimTop, AppTokens.tankRimMid, AppTokens.tankRimBottom],
          stops: [0, 0.6, 1],
        ).createShader(Rect.fromLTWH(0, 0, w, surfY + 14)),
    );

    // Overhead canopy glow
    final topGlowCenter = Offset(w * 0.45, surfY * 0.25);
    canvas.drawRect(
      Rect.fromLTWH(0, 0, w, surfY + 14),
      Paint()
        ..shader = RadialGradient(
          colors: const [Color(0x33E6F6F2), Color(0x00182226)],
        ).createShader(Rect.fromCircle(center: topGlowCenter, radius: w * 0.48)),
    );

    // Clip underwater column below wavy meniscus
    canvas.save();
    canvas.clipPath(_waterBodyPath(w, h, surfY));

    // ADA clear sunlit freshwater gradient
    canvas.drawRect(
      Rect.fromLTWH(0, surfY - 20, w, h - surfY + 30),
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [
            AppTokens.tankWater0,
            AppTokens.tankWater1,
            AppTokens.tankWater2,
            AppTokens.tankWater3,
            AppTokens.tankWater4,
          ],
          stops: [0.0, 0.18, 0.55, 0.85, 1.0],
        ).createShader(Rect.fromLTWH(0, surfY, w, h - surfY)),
    );

    // Overhead sunlight bloom
    final sunCenter = Offset(w * 0.42, surfY + h * 0.08);
    canvas.drawRect(
      Rect.fromLTWH(0, surfY - 10, w, h),
      Paint()
        ..shader = RadialGradient(
          colors: const [Color(0x4CDAF5F0), Color(0x1A82C6C4), Color(0x000D2126)],
          stops: const [0, 0.45, 1],
        ).createShader(Rect.fromCircle(center: sunCenter, radius: w * 0.54)),
    );

    _drawLightRays(canvas, w, h, surfY);

    // LAYER 2: Distant silhouettes & Background objects
    _drawDistantStones(canvas, w, h);
    _drawObjectsLayer(canvas, 'background', w, h);

    // Far fish (z < 0.88)
    for (final f in fish.where((f) => f.z < 0.88)) {
      _drawFish(canvas, f, w, h);
    }

    // LAYER 3: Substrate, Midground objects & Floor caustics
    _drawSubstrate(canvas, w, h);
    _drawObjectsLayer(canvas, 'midground', w, h);
    _drawFloorCaustics(canvas, w, h);

    // LAYER 4: Near & Foreground fish (z >= 0.88)
    for (final f in fish.where((f) => f.z >= 0.88)) {
      _drawFish(canvas, f, w, h);
    }

    // LAYER 5: Foreground objects
    _drawObjectsLayer(canvas, 'foreground', w, h);

    // LAYER 6: Micro-particles, Oxygen bubbles & Sinking pellets
    _drawParticlesAndBubbles(canvas, w, h, surfY);

    // Optical glass edge vignette
    canvas.drawRect(
      fullRect,
      Paint()
        ..shader = RadialGradient(
          colors: const [Color(0x00000000), Color(0x57040A0C)],
          stops: const [0.55, 1.0],
        ).createShader(Rect.fromCircle(center: Offset(w * 0.5, h * 0.48), radius: w * 0.72)),
    );

    canvas.restore();

    // Luminous surface meniscus
    _drawWaterMeniscus(canvas, w, surfY);

    // Interactive Aquascape Studio selection halo & glass beads
    if (editMode) {
      _drawStudioOverlays(canvas, w, h);
    }
  }

  Path _waterBodyPath(double w, double h, double surfY) {
    final path = Path()..moveTo(0, surfY);
    const segs = 24;
    for (var i = 0; i <= segs; i++) {
      final x = (i / segs) * w;
      final wave =
          math.sin(i * 0.48 + time * 1.25) * 2.8 +
          math.cos(i * 0.9 - time * 0.9) * 1.4;
      path.lineTo(x, surfY + wave);
    }
    path
      ..lineTo(w, h + 10)
      ..lineTo(0, h + 10)
      ..close();
    return path;
  }

  void _drawWaterMeniscus(Canvas canvas, double w, double surfY) {
    final path = Path();
    const segs = 28;
    for (var i = 0; i <= segs; i++) {
      final x = (i / segs) * w;
      final wave =
          math.sin(i * 0.48 + time * 1.25) * 2.8 +
          math.cos(i * 0.9 - time * 0.9) * 1.4;
      if (i == 0) {
        path.moveTo(x, surfY + wave);
      } else {
        path.lineTo(x, surfY + wave);
      }
    }
    canvas.drawPath(
      path,
      Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = 7
        ..color = const Color(0x17D7F6F2),
    );
    canvas.drawPath(
      path,
      Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.8
        ..shader = const LinearGradient(
          colors: [Color(0x29D7F0EE), Color(0x9EEBFCFA), Color(0x75DCF6F4), Color(0x26C8E8E6)],
          stops: [0, 0.38, 0.68, 1],
        ).createShader(Rect.fromLTWH(0, surfY - 4, w, 8)),
    );
  }

  void _drawLightRays(Canvas canvas, double w, double h, double surfY) {
    const rays = [
      (0.22, 0.08, 0.09, 0.19, 0.09),
      (0.44, 0.11, 0.07, 0.24, 0.11),
      (0.67, 0.07, 0.08, 0.17, 0.075),
    ];
    for (var i = 0; i < rays.length; i++) {
      final r = rays[i];
      final drift = math.sin(time * 0.42 + i * 2.1) * 0.018;
      final pulse = 0.82 + 0.18 * math.sin(time * 0.68 + i * 1.6);
      final x1 = (r.$1 + drift) * w;
      final x2 = (r.$1 + r.$2 + drift) * w;
      final bx1 = (r.$1 + r.$3 - 0.03 + drift * 1.4) * w;
      final bx2 = (r.$1 + r.$3 + r.$4 + drift * 1.4) * w;
      final a = r.$5 * pulse;

      final p = Path()
        ..moveTo(x1, surfY)
        ..lineTo(x2, surfY)
        ..lineTo(bx2, h * 0.94)
        ..lineTo(bx1, h * 0.94)
        ..close();

      canvas.drawPath(
        p,
        Paint()
          ..shader = LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: [
              Color.fromRGBO(226, 250, 245, a),
              Color.fromRGBO(170, 224, 218, a * 0.32),
              const Color(0x00AAE0DA),
            ],
            stops: const [0, 0.62, 1],
          ).createShader(Rect.fromLTRB(bx1, surfY, bx2, h * 0.94)),
      );
    }
  }

  void _drawDistantStones(Canvas canvas, double w, double h) {
    final p = Paint()..color = const Color(0xA80E1E21);
    canvas.drawPath(
      Path()
        ..moveTo(w * 0.02, h * 0.88)
        ..quadraticBezierTo(w * 0.12, h * 0.66, w * 0.25, h * 0.77)
        ..quadraticBezierTo(w * 0.34, h * 0.82, w * 0.40, h * 0.88)
        ..close(),
      p,
    );
    canvas.drawPath(
      Path()
        ..moveTo(w * 0.68, h * 0.88)
        ..quadraticBezierTo(w * 0.82, h * 0.68, w * 0.96, h * 0.79)
        ..lineTo(w, h * 0.88)
        ..close(),
      p,
    );
  }

  void _drawSubstrate(Canvas canvas, double w, double h) {
    final soil = Path()
      ..moveTo(0, h * 0.83)
      ..quadraticBezierTo(w * 0.22, h * 0.78, w * 0.42, h * 0.85)
      ..quadraticBezierTo(w * 0.65, h * 0.88, w * 0.84, h * 0.81)
      ..quadraticBezierTo(w * 0.94, h * 0.79, w, h * 0.82)
      ..lineTo(w, h)
      ..lineTo(0, h)
      ..close();
    canvas.drawPath(
      soil,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFF232824), Color(0xFF121513)],
        ).createShader(Rect.fromLTWH(0, h * 0.78, w, h * 0.22)),
    );

    final sand = Path()
      ..moveTo(0, h * 0.90)
      ..quadraticBezierTo(w * 0.28, h * 0.86, w * 0.50, h * 0.84)
      ..quadraticBezierTo(w * 0.72, h * 0.85, w, h * 0.91)
      ..lineTo(w, h)
      ..lineTo(0, h)
      ..close();
    canvas.drawPath(
      sand,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFF8A816E), Color(0xFF6B6556), Color(0xFF3D3B34)],
          stops: [0, 0.38, 1],
        ).createShader(Rect.fromLTWH(0, h * 0.84, w, h * 0.16)),
    );
  }

  void _drawFloorCaustics(Canvas canvas, double w, double h) {
    for (var i = 0; i < 5; i++) {
      final cx = (0.26 + i * 0.12 + math.sin(time * 0.9 + i * 1.4) * 0.03) * w;
      final cy = (0.88 + math.cos(time * 0.7 + i) * 0.015) * h;
      final rx = 20.0 + math.sin(time * 1.3 + i) * 6.0;
      final alpha = 0.065 + 0.03 * math.sin(time * 1.7 + i * 2.1);
      final rect = Rect.fromCenter(center: Offset(cx, cy), width: rx * 2, height: rx * 0.65);
      canvas.drawOval(
        rect,
        Paint()
          ..blendMode = BlendMode.screen
          ..shader = RadialGradient(
            colors: [Color.fromRGBO(218, 245, 240, alpha), const Color(0x00DAF5F0)],
          ).createShader(rect),
      );
    }
  }

  void _drawObjectsLayer(Canvas canvas, String layerName, double w, double h) {
    for (final obj in objects) {
      if (obj.layer != layerName) continue;
      AquascapePainter.drawObject(canvas, obj, w, h, time);
    }
  }

  void _drawFish(Canvas canvas, _Fish f, double w, double h) {
    final x = f.x * w;
    final y = f.y * h;
    final scale = f.z * (w / 900.0).clamp(0.55, 1.2);
    final len = f.size * scale;
    final pitch = math.atan2(f.vy, f.vx.abs() + 0.018).clamp(-0.34, 0.34);
    final flipX = f.turnFlip.abs() < 0.14
        ? (f.turnFlip >= 0 ? 0.14 : -0.14)
        : f.turnFlip;
    final wag = math.sin(f.phase) * (len * 0.17);
    final bend = math.sin(f.phase - 0.9) * (len * 0.045);

    canvas.save();
    canvas.translate(x, y);
    canvas.scale(flipX, 1.0);
    canvas.rotate(pitch);

    if (f.species == 'neon') {
      _paintNeonTetra(canvas, len, bend, wag);
    } else if (f.species == 'rasbora') {
      _paintHarlequinRasbora(canvas, len, bend, wag);
    } else {
      _paintVeilGuppy(canvas, len, bend, wag, f.phase);
    }
    canvas.restore();
  }

  void _paintNeonTetra(Canvas canvas, double L, double bend, double wag) {
    final H = L * 0.29;
    // Forked caudal fin
    final tail = Path()
      ..moveTo(-L * 0.44, bend * 0.6)
      ..quadraticBezierTo(-L * 0.62, -H * 0.95 + wag * 0.85, -L * 0.78, -H * 1.15 + wag)
      ..lineTo(-L * 0.59, wag * 0.65)
      ..lineTo(-L * 0.77, H * 1.12 + wag)
      ..quadraticBezierTo(-L * 0.60, H * 0.92 + wag * 0.85, -L * 0.44, bend * 0.6)
      ..close();
    canvas.drawPath(tail, Paint()..color = const Color(0x70D2EEF5));

    // Dorsal fin
    canvas.drawPath(
      Path()
        ..moveTo(L * 0.04, -H * 0.82)
        ..quadraticBezierTo(-L * 0.06, -H * 1.72, -L * 0.20, -H * 0.74)
        ..close(),
      Paint()..color = const Color(0x61DCF5F8),
    );

    // Body
    final body = Path()
      ..moveTo(L * 0.50, 0)
      ..cubicTo(L * 0.34, -H * 1.04, -L * 0.12, -H * 0.98 + bend * 0.3, -L * 0.47, bend * 0.6)
      ..cubicTo(-L * 0.12, H * 0.98 + bend * 0.3, L * 0.34, H * 1.02, L * 0.50, 0)
      ..close();
    canvas.drawPath(
      body,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFF627B74), Color(0xFFC7D9D8), Color(0xFFE4ECEC), Color(0xFFA8B8B6)],
          stops: [0, 0.42, 0.75, 1],
        ).createShader(Rect.fromLTWH(-L * 0.5, -H, L, H * 2)),
    );

    canvas.save();
    canvas.clipPath(body);
    // Crimson lower posterior stripe
    canvas.drawOval(
      Rect.fromCenter(center: Offset(-L * 0.19, H * 0.44 + bend * 0.3), width: L * 0.66, height: H * 1.04),
      Paint()
        ..shader = const LinearGradient(
          colors: [Color(0xFFE63946), Color(0xFFF24C4E), Color(0x00F24C4E)],
          stops: [0, 0.7, 1],
        ).createShader(Rect.fromLTRB(-L * 0.46, 0, L * 0.12, H)),
    );
    // Iridescent turquoise lateral stripe
    canvas.drawPath(
      Path()
        ..moveTo(L * 0.37, -H * 0.16)
        ..quadraticBezierTo(0, -H * 0.24 + bend * 0.2, -L * 0.34, -H * 0.04 + bend * 0.5),
      Paint()
        ..style = PaintingStyle.stroke
        ..strokeWidth = H * 0.40
        ..strokeCap = StrokeCap.round
        ..shader = const LinearGradient(
          colors: [Color(0xFF7CF6FF), Color(0xFF29D4EE), Color(0x2E29D4EE)],
          stops: [0, 0.55, 1],
        ).createShader(Rect.fromLTRB(-L * 0.36, -H * 0.3, L * 0.38, H * 0.1)),
    );
    canvas.restore();

    _paintEye(canvas, L * 0.33, -H * 0.12, H * 0.30, const Color(0xFF8CF2FF));
  }

  void _paintHarlequinRasbora(Canvas canvas, double L, double bend, double wag) {
    final H = L * 0.35;
    final tail = Path()
      ..moveTo(-L * 0.42, bend * 0.55)
      ..quadraticBezierTo(-L * 0.60, -H * 0.92 + wag * 0.85, -L * 0.78, -H * 1.06 + wag)
      ..lineTo(-L * 0.58, wag * 0.55)
      ..lineTo(-L * 0.77, H * 1.04 + wag)
      ..quadraticBezierTo(-L * 0.58, H * 0.88 + wag * 0.85, -L * 0.42, bend * 0.55)
      ..close();
    canvas.drawPath(tail, Paint()..color = const Color(0x99E88660));

    canvas.drawPath(
      Path()
        ..moveTo(L * 0.02, -H * 0.84)
        ..quadraticBezierTo(-L * 0.08, -H * 1.66, -L * 0.22, -H * 0.68)
        ..close(),
      Paint()..color = const Color(0x7AEB9168),
    );

    final body = Path()
      ..moveTo(L * 0.49, 0)
      ..cubicTo(L * 0.30, -H * 1.08, -L * 0.10, -H * 0.96 + bend * 0.3, -L * 0.45, bend * 0.55)
      ..cubicTo(-L * 0.10, H * 0.96 + bend * 0.3, L * 0.30, H * 1.06, L * 0.49, 0)
      ..close();
    canvas.drawPath(
      body,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topCenter,
          end: Alignment.bottomCenter,
          colors: [Color(0xFF9E6E52), Color(0xFFDFAC8E), Color(0xFFEED6C4), Color(0xFFC2AE9E)],
          stops: [0, 0.36, 0.68, 1],
        ).createShader(Rect.fromLTWH(-L * 0.5, -H, L, H * 2)),
    );

    canvas.save();
    canvas.clipPath(body);
    canvas.drawPath(
      Path()
        ..moveTo(L * 0.04, -H * 0.34)
        ..quadraticBezierTo(-L * 0.18, -H * 0.12 + bend * 0.3, -L * 0.45, bend * 0.55)
        ..quadraticBezierTo(-L * 0.18, H * 0.30 + bend * 0.3, -L * 0.03, H * 0.48)
        ..close(),
      Paint()..color = const Color(0xE8161B23),
    );
    canvas.restore();

    _paintEye(canvas, L * 0.33, -H * 0.10, H * 0.26, const Color(0xFFE8C698));
  }

  void _paintVeilGuppy(Canvas canvas, double L, double bend, double wag, double phase) {
    final H = L * 0.25;
    final wag2 = math.sin(phase - 1.1) * (L * 0.22);

    final veil = Path()
      ..moveTo(-L * 0.34, bend * 0.5)
      ..cubicTo(-L * 0.58, -H * 1.6 + wag * 0.8, -L * 0.84, -H * 2.1 + wag2, -L * 1.02, -H * 1.2 + wag2)
      ..quadraticBezierTo(-L * 0.96, wag2 * 1.05, -L * 1.00, H * 1.25 + wag2)
      ..cubicTo(-L * 0.82, H * 2.1 + wag2, -L * 0.56, H * 1.55 + wag * 0.8, -L * 0.34, bend * 0.5)
      ..close();
    canvas.drawPath(
      veil,
      Paint()
        ..shader = const LinearGradient(
          colors: [Color(0xD9F0D498), Color(0x9EEBAE76), Color(0x47FCECCC)],
          stops: [0, 0.55, 1],
        ).createShader(Rect.fromLTRB(-L * 1.02, -H * 2.1, -L * 0.34, H * 2.1)),
    );

    final body = Path()
      ..moveTo(L * 0.48, -H * 0.06)
      ..cubicTo(L * 0.28, -H * 0.94, -L * 0.08, -H * 0.84 + bend * 0.3, -L * 0.38, bend * 0.5)
      ..cubicTo(-L * 0.08, H * 0.84 + bend * 0.3, L * 0.28, H * 0.98, L * 0.48, -H * 0.06)
      ..close();
    canvas.drawPath(
      body,
      Paint()
        ..shader = const LinearGradient(
          begin: Alignment.topRight,
          end: Alignment.bottomLeft,
          colors: [Color(0xFFD8C79F), Color(0xFFF5EBD4), Color(0xFFE2BA84), Color(0xFFB89668)],
          stops: [0, 0.45, 0.85, 1],
        ).createShader(Rect.fromLTWH(-L * 0.4, -H, L * 0.9, H * 2)),
    );

    _paintEye(canvas, L * 0.32, -H * 0.12, H * 0.30, const Color(0xFFF0DFB8));
  }

  void _paintEye(Canvas canvas, double ex, double ey, double er, Color iris) {
    canvas.drawCircle(Offset(ex, ey), er, Paint()..color = iris);
    canvas.drawCircle(Offset(ex + er * 0.12, ey), er * 0.58, Paint()..color = const Color(0xFF0A0D10));
    canvas.drawCircle(
      Offset(ex + er * 0.24, ey - er * 0.24),
      er * 0.24,
      Paint()..color = const Color(0xE0FFFFFF),
    );
  }

  void _drawParticlesAndBubbles(Canvas canvas, double w, double h, double surfY) {
    for (final p in particles) {
      final py = p.ny * h;
      if (py < surfY + 6) continue;
      canvas.drawCircle(
        Offset(p.nx * w, py),
        p.r,
        Paint()..color = Color.fromRGBO(225, 242, 238, p.alpha),
      );
    }

    final bubbleFill = Paint()..color = const Color(0x17DCF8F6);
    final bubbleRim = Paint()
      ..color = const Color(0x6BDCF8F6)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 0.9;
    final bubbleSpec = Paint()..color = const Color(0xB8FFFFFF);
    for (final b in bubbles) {
      final bx = b.nx * w;
      final by = b.ny * h;
      if (by < surfY + 4) continue;
      canvas.drawCircle(Offset(bx, by), b.r, bubbleFill);
      canvas.drawCircle(Offset(bx, by), b.r, bubbleRim);
      canvas.drawCircle(
        Offset(bx - b.r * 0.32, by - b.r * 0.32),
        math.max(0.5, b.r * 0.26),
        bubbleSpec,
      );
    }

    for (final g in pellets) {
      canvas.drawCircle(
        Offset(g.nx * w, g.ny * h),
        g.r,
        Paint()..color = AppTokens.pellet.withValues(alpha: g.life.clamp(0.0, 0.92)),
      );
    }
  }

  void _drawStudioOverlays(Canvas canvas, double w, double h) {
    if (snapActive) {
      canvas.drawPath(
        Path()
          ..moveTo(w * 0.05, h * 0.855)
          ..quadraticBezierTo(w * 0.5, h * 0.84, w * 0.95, h * 0.855),
        Paint()
          ..color = const Color(0x52E6F6F2)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.2,
      );
    }

    if (selectedId == null) return;
    final selIdx = objects.indexWhere((o) => o.id == selectedId);
    if (selIdx == -1) return;
    final selObj = objects[selIdx];
    final m = metricsOf(selObj);
    final hdl = handlesOf(selObj);

    // Subtle optical halo ring (bukan kotak keras)
    canvas.drawCircle(
      m.center,
      m.haloR + 10,
      Paint()
        ..shader = RadialGradient(
          colors: const [Color(0x00FFFFFF), Color(0x26E8F8F6), Color(0x00E8F8F6)],
          stops: const [0.55, 0.78, 1.0],
        ).createShader(Rect.fromCircle(center: m.center, radius: m.haloR + 10)),
    );
    canvas.drawCircle(
      m.center,
      m.haloR,
      Paint()
        ..color = const Color(0xA6FFFFFF)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.35,
    );

    // Connector stems
    final stemPaint = Paint()
      ..color = const Color(0x66FFFFFF)
      ..strokeWidth = 1.1;
    canvas.drawLine(
      Offset(m.center.dx, m.center.dy - m.haloR),
      Offset(hdl.rot.dx, hdl.rot.dy + 11),
      stemPaint,
    );
    canvas.drawLine(
      Offset(m.center.dx + m.haloR, m.center.dy),
      Offset(hdl.resize.dx - 11, hdl.resize.dy),
      stemPaint,
    );

    _drawGlassBead(canvas, hdl.rot, isRotate: true, active: activeGesture == _EditGestureMode.rotate);
    _drawGlassBead(canvas, hdl.resize, isRotate: false, active: activeGesture == _EditGestureMode.resize);
  }

  void _drawGlassBead(
    Canvas canvas,
    Offset pos, {
    required bool isRotate,
    required bool active,
  }) {
    final r = active ? 13.5 : 11.5;
    canvas.drawCircle(pos + const Offset(0, 2), r + 1, Paint()..color = const Color(0x4A000000));
    canvas.drawCircle(
      pos,
      r,
      Paint()
        ..shader = RadialGradient(
          center: const Alignment(-0.3, -0.35),
          colors: [
            Colors.white.withValues(alpha: active ? 0.56 : 0.38),
            const Color(0xFFCFDCE0).withValues(alpha: active ? 0.28 : 0.18),
          ],
        ).createShader(Rect.fromCircle(center: pos, radius: r)),
    );
    canvas.drawCircle(
      pos,
      r,
      Paint()
        ..color = const Color(0xCCFFFFFF)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.25,
    );

    final iconPaint = Paint()
      ..color = const Color(0xF5FFFFFF)
      ..style = PaintingStyle.stroke
      ..strokeWidth = 1.5
      ..strokeCap = StrokeCap.round;

    if (isRotate) {
      canvas.drawArc(
        Rect.fromCircle(center: pos, radius: 4.5),
        -math.pi * 0.75,
        math.pi * 1.35,
        false,
        iconPaint,
      );
    } else {
      canvas.drawLine(pos + const Offset(-3.5, 3.5), pos + const Offset(3.5, -3.5), iconPaint);
      canvas.drawLine(pos + const Offset(0.5, -3.5), pos + const Offset(3.5, -3.5), iconPaint);
      canvas.drawLine(pos + const Offset(3.5, -3.5), pos + const Offset(3.5, -0.5), iconPaint);
    }
  }

  @override
  bool shouldRepaint(covariant _AquariumScenePainter oldDelegate) => true;
}
