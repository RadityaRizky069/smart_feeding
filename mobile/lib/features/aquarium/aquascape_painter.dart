import 'dart:math' as math;

import 'package:material_ui/material_ui.dart';

import '../../models/aquascape.dart';

/// Renderer prosedural 23 objek dekorasi air tawar — port 1:1 dari
/// `public/assets/aquascape-catalog.js`. Dipakai bersama oleh kanvas
/// akuarium 60 FPS dan thumbnail Object Library.
abstract final class AquascapePainter {
  static double _hashSeed(String id) {
    var h = 2166136261;
    for (var i = 0; i < id.length; i++) {
      h ^= id.codeUnitAt(i);
      h = (h * 16777619) & 0xFFFFFFFF;
    }
    return (h % 6283) / 1000.0;
  }

  static Offset _evalQuad(Offset p0, Offset p1, Offset p2, double t) {
    final omt = 1.0 - t;
    return Offset(
      omt * omt * p0.dx + 2 * omt * t * p1.dx + t * t * p2.dx,
      omt * omt * p0.dy + 2 * omt * t * p1.dy + t * t * p2.dy,
    );
  }

  static void drawObject(
    Canvas canvas,
    AquascapeObject obj,
    double w,
    double h,
    double time, {
    double? alphaOverride,
  }) {
    final px = obj.x * w;
    final py = obj.y * h;
    final baseScale = (w / 960.0).clamp(0.45, 1.3);
    final layerScale = obj.layer == 'background'
        ? 0.88
        : obj.layer == 'foreground'
        ? 1.06
        : 1.0;
    final finalScale = obj.scale * baseScale * layerScale;
    final rotRad = obj.rotation * math.pi / 180.0;
    final seed = _hashSeed(obj.id);
    final alpha = alphaOverride ?? (obj.layer == 'background' ? 0.80 : 1.0);

    canvas.save();
    canvas.translate(px, py);
    canvas.rotate(rotRad);
    canvas.scale((obj.flipX ? -1.0 : 1.0) * finalScale, finalScale);

    if (alpha < 0.99) {
      canvas.saveLayer(
        const Rect.fromLTRB(-180, -240, 180, 140),
        Paint()..color = Color.fromRGBO(255, 255, 255, alpha),
      );
      paintLocalShape(canvas, obj.objectType, time, seed);
      canvas.restore();
    } else {
      paintLocalShape(canvas, obj.objectType, time, seed);
    }
    canvas.restore();
  }

  static void paintLocalShape(
    Canvas canvas,
    String objectType,
    double time,
    double seed,
  ) {
    switch (objectType) {
      // ── A. BATU ──
      case 'small_stone':
        _shadow(canvas, 0, 12, 26, 7);
        _ovalRock(canvas, -6, 2, 16, 10, -0.15, const Color(0xFF7B8585), const Color(0xFF4B5456), const Color(0xFF262D2E));
        _ovalRock(canvas, 11, 5, 11, 7, 0.2, const Color(0xFF6B7474), const Color(0xFF3E4648), const Color(0xFF212728));
      case 'medium_rock':
        _shadow(canvas, 0, 26, 48, 12);
        _facetedRock(canvas, const [Offset(-44, 24), Offset(-30, -18), Offset(4, -30), Offset(36, -8), Offset(44, 24)], const Color(0xFF6E7A7C), const Color(0xFF424B4E), const Color(0xFF202628));
      case 'large_rock':
        _shadow(canvas, 0, 38, 70, 16);
        _facetedRock(canvas, const [Offset(-68, 34), Offset(-52, -16), Offset(-14, -46), Offset(28, -36), Offset(62, -4), Offset(66, 36)], const Color(0xFF738082), const Color(0xFF3F494C), const Color(0xFF1D2325));
      case 'seiryu_rock':
        _shadow(canvas, 0, 34, 58, 14);
        _facetedRock(canvas, const [Offset(-56, 32), Offset(-38, -24), Offset(-2, -42), Offset(26, -26), Offset(54, 14), Offset(48, 34)], const Color(0xFF6B797C), const Color(0xFF3C4649), const Color(0xFF1C2325));
        // Urat kalsit khas batu Seiryu
        canvas.drawPath(
          Path()
            ..moveTo(-18, -20)
            ..lineTo(4, -2)
            ..lineTo(24, 18),
          Paint()
            ..color = const Color(0x38DCE8E6)
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1.6,
        );
      case 'lava_rock':
        _shadow(canvas, 0, 32, 54, 13);
        _facetedRock(canvas, const [Offset(-52, 30), Offset(-44, -12), Offset(-16, -38), Offset(22, -32), Offset(48, -6), Offset(50, 30)], const Color(0xFF6B4E46), const Color(0xFF44312D), const Color(0xFF211715));
        final porePaint = Paint()..color = const Color(0x4D140C0B);
        for (final p in const [Offset(-20, -6), Offset(6, -14), Offset(22, 4), Offset(-8, 12), Offset(14, 16)]) {
          canvas.drawCircle(p, 3.2, porePaint);
        }
      case 'rock_cluster':
        _shadow(canvas, 0, 34, 74, 16);
        _facetedRock(canvas, const [Offset(-72, 32), Offset(-52, -26), Offset(-12, -40), Offset(24, -12), Offset(30, 34)], const Color(0xFF687476), const Color(0xFF3D4648), const Color(0xFF1F2527));
        _facetedRock(canvas, const [Offset(4, 34), Offset(20, -10), Offset(52, -8), Offset(70, 34)], const Color(0xFF5A6668), const Color(0xFF343D3F), const Color(0xFF1A2022));

      // ── B. ORNAMEN KARANG (Dekoratif Air Tawar) ──
      case 'branching_coral_ornament':
        _shadow(canvas, 0, 38, 42, 10);
        _ovalRock(canvas, 0, 32, 30, 9, 0, const Color(0xFF8C8478), const Color(0xFF5D564D), const Color(0xFF35312C));
        for (final b in const [
          (Offset(-6, 28), Offset(-24, 4), Offset(-42, -16), 11.0, 4.0),
          (Offset(-4, 26), Offset(-16, -8), Offset(-22, -40), 10.0, 3.5),
          (Offset(0, 26), Offset(2, -12), Offset(4, -46), 11.0, 3.8),
          (Offset(4, 26), Offset(18, -6), Offset(26, -38), 10.0, 3.5),
          (Offset(8, 28), Offset(26, 6), Offset(44, -14), 10.0, 3.8),
        ]) {
          _taperedBranch(canvas, b.$1, b.$2, b.$3, b.$4, b.$5, const Color(0xFFA89E8E), const Color(0xFFD4CBB9), const Color(0x66FFFDF8));
        }
      case 'rounded_coral_ornament':
        _shadow(canvas, 0, 24, 40, 10);
        _ovalRock(canvas, 0, 2, 38, 28, 0, const Color(0xFFD6CCB9), const Color(0xFFA89E8D), const Color(0xFF5E564B));
        final ridgePaint = Paint()
          ..color = const Color(0x4750463C)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 2.0
          ..strokeCap = StrokeCap.round;
        for (var i = -2; i <= 2; i++) {
          final y = i * 8.5;
          canvas.drawPath(
            Path()
              ..moveTo(-24, y)
              ..quadraticBezierTo(0, y - 6, 24, y),
            ridgePaint,
          );
        }
      case 'reef_arch_ornament':
        _shadow(canvas, 0, 34, 62, 13);
        final archPath = Path()
          ..moveTo(-60, 32)
          ..quadraticBezierTo(-56, -42, 0, -42)
          ..quadraticBezierTo(56, -42, 60, 32)
          ..lineTo(34, 32)
          ..quadraticBezierTo(30, -14, 0, -14)
          ..quadraticBezierTo(-30, -14, -34, 32)
          ..close();
        canvas.drawPath(
          archPath,
          Paint()
            ..shader = const LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [Color(0xFFC8BFB0), Color(0xFF8C8477), Color(0xFF47423B)],
            ).createShader(const Rect.fromLTWH(-60, -42, 120, 74)),
        );
      case 'fan_ornament':
        final sway = math.sin(time * 0.9 + seed) * 4.5;
        final stemPaint = Paint()
          ..color = const Color(0xB8C8BDA8)
          ..style = PaintingStyle.stroke
          ..strokeCap = StrokeCap.round;
        for (var i = -3; i <= 3; i++) {
          final tx = i * 13.0 + sway;
          final ty = -78.0 + (i.abs() * 6.0);
          canvas.drawPath(
            Path()
              ..moveTo(0, 12)
              ..quadraticBezierTo(tx * 0.45, -34, tx, ty),
            stemPaint..strokeWidth = 2.0 - i.abs() * 0.16,
          );
        }

      // ── C. KAYU DRIFTWOOD ──
      case 'spider_wood':
        _taperedBranch(canvas, const Offset(-72, 42), const Offset(-14, -18), const Offset(92, -6), 22, 5, const Color(0xFF36271C), const Color(0xFF4C3727), const Color(0x47B09470));
        _taperedBranch(canvas, const Offset(-32, 6), const Offset(20, -40), const Offset(72, -66), 13, 2.5, const Color(0xFF3E2D20), const Color(0xFF58402E), const Color(0x47B09470));
        _taperedBranch(canvas, const Offset(-48, 16), const Offset(-74, -26), const Offset(-56, -58), 10, 2.2, const Color(0xFF302218), const Color(0xFF463324), const Color(0x40B09470));
        _taperedBranch(canvas, const Offset(-28, 18), const Offset(12, 34), const Offset(52, 52), 11, 3.0, const Color(0xFF2C1F16), const Color(0xFF412F21), const Color(0x38B09470));
      case 'branching_wood':
        _taperedBranch(canvas, const Offset(-52, 46), const Offset(-12, 0), const Offset(36, -54), 19, 4, const Color(0xFF38271B), const Color(0xFF523B29), const Color(0x47B49772));
        _taperedBranch(canvas, const Offset(-18, 10), const Offset(-44, -24), const Offset(-66, -48), 12, 2.8, const Color(0xFF322319), const Color(0xFF4B3525), const Color(0x40B49772));
        _taperedBranch(canvas, const Offset(4, -12), const Offset(42, -16), const Offset(68, -28), 10, 2.4, const Color(0xFF3A291D), const Color(0xFF563E2B), const Color(0x40B49772));
      case 'curved_wood':
        _shadow(canvas, 0, 22, 68, 10);
        _taperedBranch(canvas, const Offset(-68, 22), const Offset(-4, -34), const Offset(70, 20), 20, 7, const Color(0xFF37261B), const Color(0xFF543C2A), const Color(0x4AB89B76));
      case 'small_roots':
        _taperedBranch(canvas, const Offset(-38, 16), const Offset(-4, -6), const Offset(38, 14), 10, 3, const Color(0xFF36261B), const Color(0xFF503928), const Color(0x40B09470));
        _taperedBranch(canvas, const Offset(-10, 2), const Offset(14, -16), const Offset(36, -12), 6, 2, const Color(0xFF302218), const Color(0xFF4A3424), const Color(0x38B09470));

      // ── D. TANAMAN AIR ──
      case 'anubias':
        final leaves = const [
          (-2.3, 38.0, 17.0, 0.2),
          (-1.7, 46.0, 20.0, 1.1),
          (-1.15, 42.0, 18.0, 2.0),
          (-2.65, 32.0, 15.0, 2.9),
          (-0.75, 34.0, 15.0, 0.8),
        ];
        for (final l in leaves) {
          final sway = math.sin(time * 1.05 + seed + l.$4) * 0.06;
          canvas.save();
          canvas.rotate(l.$1 + sway);
          _drawLeaf(canvas, l.$2, l.$3, const Color(0xFF1B4332), const Color(0xFF2D6A4F), const Color(0xFF469B74));
          canvas.restore();
        }
      case 'java_fern':
        final fronds = const [
          (-2.05, 68.0, 14.0, 0.3),
          (-1.72, 82.0, 16.0, 1.4),
          (-1.42, 76.0, 15.0, 2.2),
          (-1.15, 64.0, 13.0, 3.1),
          (-2.32, 54.0, 12.0, 0.9),
        ];
        for (final f in fronds) {
          final sway = math.sin(time * 0.95 + seed + f.$4) * 0.07;
          canvas.save();
          canvas.translate(0, 18);
          canvas.rotate(f.$1 + sway);
          _drawLeaf(canvas, f.$2, f.$3, const Color(0xFF1F4D37), const Color(0xFF357A54), const Color(0xFF52A36F));
          canvas.restore();
        }
      case 'aquarium_moss':
        _shadow(canvas, 0, 14, 46, 8);
        for (final m in const [
          (Offset(-24, 4), 22.0, 13.0, Color(0xFF2C6640)),
          (Offset(0, -2), 26.0, 16.0, Color(0xFF3A8050)),
          (Offset(24, 4), 21.0, 12.0, Color(0xFF2B633E)),
          (Offset(-10, 8), 20.0, 10.0, Color(0xFF47945E)),
          (Offset(14, 8), 18.0, 10.0, Color(0xFF3D8553)),
        ]) {
          canvas.drawOval(
            Rect.fromCenter(center: m.$1, width: m.$2 * 2, height: m.$3 * 2),
            Paint()..color = m.$4,
          );
        }
      case 'vallisneria':
        for (var i = -3; i <= 3; i++) {
          final bx = i * 11.0;
          final len = 138.0 - (i.abs() * 14.0);
          final sway = math.sin(time * 0.85 + seed + i * 0.7) * 11.0;
          final tx = bx + i * 4.0 + sway;
          final ty = -len;
          final cx = bx + (tx - bx) * 0.45;
          final cy = -len * 0.52;
          final wBlade = 5.0 - i.abs() * 0.35;
          final path = Path()
            ..moveTo(bx - wBlade, 10)
            ..quadraticBezierTo(cx - wBlade * 0.8, cy, tx, ty)
            ..quadraticBezierTo(cx + wBlade * 0.8, cy, bx + wBlade, 10)
            ..close();
          canvas.drawPath(
            path,
            Paint()
              ..shader = LinearGradient(
                begin: Alignment.bottomCenter,
                end: Alignment.topCenter,
                colors: const [Color(0xD61D4A34), Color(0xC2337851), Color(0x9E59A874)],
              ).createShader(Rect.fromLTWH(bx - 16, ty, 32, len + 10)),
          );
        }
      case 'cryptocoryne':
        final leaves = const [
          (-2.35, 36.0, 15.0, 0.4),
          (-1.90, 44.0, 17.0, 1.3),
          (-1.45, 46.0, 17.0, 2.4),
          (-1.05, 40.0, 15.0, 3.2),
          (-0.70, 32.0, 13.0, 0.9),
        ];
        for (final l in leaves) {
          final sway = math.sin(time * 1.0 + seed + l.$4) * 0.055;
          canvas.save();
          canvas.translate(0, 10);
          canvas.rotate(l.$1 + sway);
          _drawLeaf(canvas, l.$2, l.$3, const Color(0xFF3E3B28), const Color(0xFF6B5C3B), const Color(0xFF8C6B4B));
          canvas.restore();
        }
      case 'hairgrass':
        final p = Paint()
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.65
          ..strokeCap = StrokeCap.round;
        for (var i = -5; i <= 5; i++) {
          final bx = i * 6.5;
          final len = 24.0 + ((i.abs() % 3) * 8.0);
          final sway = math.sin(time * 1.4 + seed + i * 0.6) * 4.2;
          final tx = bx + i * 1.8 + sway;
          p.color = i.isEven ? const Color(0xC7438F53) : const Color(0xBA57AB65);
          canvas.drawPath(
            Path()
              ..moveTo(bx, 12)
              ..quadraticBezierTo(bx + (tx - bx) * 0.4, 12 - len * 0.6, tx, 12 - len),
            p,
          );
        }

      // ── E. DEKORASI ──
      case 'stone_cave':
        _shadow(canvas, 0, 32, 62, 13);
        _facetedRock(canvas, const [Offset(-58, 30), Offset(-48, -18), Offset(-12, -38), Offset(28, -32), Offset(56, -8), Offset(58, 30)], const Color(0xFF687476), const Color(0xFF3D4749), const Color(0xFF1D2325));
        // Mulut gua gelap alami
        canvas.drawPath(
          Path()
            ..moveTo(-24, 30)
            ..quadraticBezierTo(-22, -6, 2, -6)
            ..quadraticBezierTo(26, -6, 28, 30)
            ..close(),
          Paint()..color = const Color(0xEB0A1113),
        );
      case 'wood_shelter':
        _shadow(canvas, 0, 24, 62, 11);
        final tube = Path()
          ..moveTo(-58, 22)
          ..quadraticBezierTo(-48, -22, 0, -24)
          ..quadraticBezierTo(48, -22, 58, 22)
          ..close();
        canvas.drawPath(
          tube,
          Paint()
            ..shader = const LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              colors: [Color(0xFF6B4F39), Color(0xFF473324), Color(0xFF241911)],
            ).createShader(const Rect.fromLTWH(-58, -24, 116, 46)),
        );
        canvas.drawOval(
          const Rect.fromCenter(center: Offset(0, 12), width: 42, height: 22),
          Paint()..color = const Color(0xE80C1011),
        );
      case 'pebble_path':
        for (final pb in const [
          (Offset(-44, 2), 9.0, 4.5, Color(0xC88A8476)),
          (Offset(-22, -4), 11.0, 5.5, Color(0xC8787266)),
          (Offset(4, 3), 12.0, 5.5, Color(0xC8968E7E)),
          (Offset(26, -3), 10.0, 5.0, Color(0xC87E786B)),
          (Offset(46, 4), 8.5, 4.0, Color(0xC88B8577)),
          (Offset(-8, 9), 8.0, 3.8, Color(0xC86B665B)),
          (Offset(18, 9), 7.5, 3.6, Color(0xC8746F63)),
        ]) {
          canvas.drawOval(
            Rect.fromCenter(center: pb.$1, width: pb.$2 * 2, height: pb.$3 * 2),
            Paint()..color = pb.$4,
          );
        }
      default:
        _shadow(canvas, 0, 22, 40, 10);
        _facetedRock(canvas, const [Offset(-36, 20), Offset(-24, -14), Offset(8, -24), Offset(34, -4), Offset(36, 20)], const Color(0xFF6E7A7C), const Color(0xFF424B4E), const Color(0xFF202628));
    }
  }

  static void _shadow(Canvas canvas, double x, double y, double rx, double ry) {
    canvas.drawOval(
      Rect.fromCenter(center: Offset(x, y), width: rx * 2, height: ry * 2),
      Paint()..color = const Color(0x70050B0C),
    );
  }

  static void _ovalRock(
    Canvas canvas,
    double x,
    double y,
    double rx,
    double ry,
    double rot,
    Color light,
    Color mid,
    Color dark,
  ) {
    canvas.save();
    canvas.translate(x, y);
    canvas.rotate(rot);
    final rect = Rect.fromCenter(center: Offset.zero, width: rx * 2, height: ry * 2);
    canvas.drawOval(
      rect,
      Paint()
        ..shader = LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [light, mid, dark],
          stops: const [0, 0.55, 1],
        ).createShader(rect),
    );
    canvas.restore();
  }

  static void _facetedRock(
    Canvas canvas,
    List<Offset> poly,
    Color light,
    Color mid,
    Color dark,
  ) {
    var minY = double.infinity;
    var maxY = -double.infinity;
    for (final p in poly) {
      if (p.dy < minY) minY = p.dy;
      if (p.dy > maxY) maxY = p.dy;
    }
    final path = Path()..addPolygon(poly, true);
    canvas.drawPath(
      path,
      Paint()
        ..shader = LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [light, mid, dark],
          stops: const [0, 0.52, 1],
        ).createShader(Rect.fromLTRB(-60, minY, 60, maxY)),
    );
    if (poly.length >= 3) {
      canvas.drawPath(
        Path()
          ..moveTo(poly[0].dx, poly[0].dy)
          ..lineTo(poly[1].dx, poly[1].dy)
          ..lineTo(poly[2].dx, poly[2].dy),
        Paint()
          ..color = const Color(0x38D2E0DC)
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1.2,
      );
    }
  }

  static void _taperedBranch(
    Canvas canvas,
    Offset p0,
    Offset p1,
    Offset p2,
    double wStart,
    double wEnd,
    Color dark,
    Color mid,
    Color rimHighlight,
  ) {
    const steps = 18;
    final leftPts = <Offset>[];
    final rightPts = <Offset>[];
    final topRidge = <Offset>[];

    for (var i = 0; i <= steps; i++) {
      final t = i / steps;
      final p = _evalQuad(p0, p1, p2, t);
      final pN = _evalQuad(p0, p1, p2, math.min(1.0, t + 0.03));
      final pP = _evalQuad(p0, p1, p2, math.max(0.0, t - 0.03));
      final dx = pN.dx - pP.dx;
      final dy = pN.dy - pP.dy;
      final mag = math.max(0.001, math.sqrt(dx * dx + dy * dy));
      final nx = -dy / mag;
      final ny = dx / mag;
      final hw = (wStart + (wEnd - wStart) * t) * 0.5;
      leftPts.add(Offset(p.dx + nx * hw, p.dy + ny * hw));
      rightPts.add(Offset(p.dx - nx * hw, p.dy - ny * hw));
      topRidge.add(Offset(p.dx, p.dy - hw * 0.42));
    }

    final body = Path()..moveTo(leftPts.first.dx, leftPts.first.dy);
    for (var i = 1; i < leftPts.length; i++) {
      body.lineTo(leftPts[i].dx, leftPts[i].dy);
    }
    for (var i = rightPts.length - 1; i >= 0; i--) {
      body.lineTo(rightPts[i].dx, rightPts[i].dy);
    }
    body.close();

    canvas.drawPath(
      body,
      Paint()
        ..shader = LinearGradient(
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
          colors: [dark, mid, dark],
          stops: const [0, 0.55, 1],
        ).createShader(Rect.fromPoints(p0, p2)),
    );

    final ridge = Path()..moveTo(topRidge.first.dx, topRidge.first.dy);
    for (var i = 1; i < topRidge.length; i++) {
      ridge.lineTo(topRidge[i].dx, topRidge[i].dy);
    }
    canvas.drawPath(
      ridge,
      Paint()
        ..color = rimHighlight
        ..style = PaintingStyle.stroke
        ..strokeWidth = math.max(1.0, wStart * 0.14)
        ..strokeCap = StrokeCap.round,
    );
  }

  static void _drawLeaf(
    Canvas canvas,
    double len,
    double wid,
    Color baseCol,
    Color midCol,
    Color tipCol,
  ) {
    final path = Path()
      ..moveTo(0, 0)
      ..cubicTo(len * 0.25, -wid * 0.7, len * 0.78, -wid * 0.55, len, 0)
      ..cubicTo(len * 0.78, wid * 0.55, len * 0.25, wid * 0.7, 0, 0)
      ..close();
    canvas.drawPath(
      path,
      Paint()
        ..shader = LinearGradient(
          colors: [baseCol, midCol, tipCol],
          stops: const [0, 0.55, 1],
        ).createShader(Rect.fromLTWH(0, -wid, len, wid * 2)),
    );
    canvas.drawLine(
      const Offset(3, 0),
      Offset(len * 0.86, 0),
      Paint()
        ..color = const Color(0x529BD7AF)
        ..strokeWidth = 1.0,
    );
  }
}

/// Thumbnail live prosedural untuk kartu Object Library Aquascape Studio.
class AquascapeThumb extends StatelessWidget {
  const AquascapeThumb({super.key, required this.objectType});

  final String objectType;

  @override
  Widget build(BuildContext context) {
    return CustomPaint(
      size: const Size(84, 58),
      painter: _AquascapeThumbPainter(objectType: objectType),
    );
  }
}

class _AquascapeThumbPainter extends CustomPainter {
  const _AquascapeThumbPainter({required this.objectType});

  final String objectType;

  @override
  void paint(Canvas canvas, Size size) {
    final meta = catalogMetaOf(objectType);
    final maxDim = math.max(meta.rx * 2.15, math.max(meta.ry * 2.15, 64.0));
    final fit = math.min(
      (size.width - 10) / maxDim,
      math.min((size.height - 8) / maxDim, 0.72),
    );

    canvas.save();
    canvas.translate(size.width * 0.5, size.height * 0.58);
    if (objectType == 'vallisneria') {
      canvas.translate(0, 14);
      canvas.scale(fit * 0.80);
    } else if (objectType == 'java_fern') {
      canvas.translate(0, 10);
      canvas.scale(fit * 0.88);
    } else {
      canvas.scale(fit);
    }
    AquascapePainter.paintLocalShape(canvas, objectType, 4.2, 1.1);
    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant _AquascapeThumbPainter oldDelegate) =>
      oldDelegate.objectType != objectType;
}
