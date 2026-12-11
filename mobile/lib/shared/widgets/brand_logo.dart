import 'package:material_ui/material_ui.dart';

/// Logo merek AquaSense — replika vektor 1:1 dari `BrandLogo` di
/// `frontend/src/components/icons.rs` (siluet ikan minimalis + gelombang air).
class BrandLogo extends StatelessWidget {
  const BrandLogo({super.key, this.size = 26});

  final double size;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    return SizedBox(
      width: size,
      height: size,
      child: CustomPaint(painter: _BrandLogoPainter(isDark: isDark)),
    );
  }
}

class _BrandLogoPainter extends CustomPainter {
  const _BrandLogoPainter({required this.isDark});

  final bool isDark;

  @override
  void paint(Canvas canvas, Size size) {
    final sx = size.width / 64.0;
    final sy = size.height / 64.0;
    canvas.save();
    canvas.scale(sx, sy);

    final fg = isDark ? Colors.white : const Color(0xFF15181C);

    // Tubuh ikan (M12 33 C20 18, 39 18, 48 31 C40 43, 21 43, 12 33 Z)
    final bodyPath = Path()
      ..moveTo(12, 33)
      ..cubicTo(20, 18, 39, 18, 48, 31)
      ..cubicTo(40, 43, 21, 43, 12, 33)
      ..close();

    final bodyPaint = Paint()
      ..shader = LinearGradient(
        begin: Alignment.topLeft,
        end: Alignment.bottomRight,
        colors: [fg, fg.withValues(alpha: 0.68)],
      ).createShader(const Rect.fromLTWH(12, 18, 36, 25));
    canvas.drawPath(bodyPath, bodyPaint);

    // Sirip ekor (M46 31 L58 22 L55 31 L58 40 Z)
    final tailPath = Path()
      ..moveTo(46, 31)
      ..lineTo(58, 22)
      ..lineTo(55, 31)
      ..lineTo(58, 40)
      ..close();
    canvas.drawPath(tailPath, Paint()..color = fg.withValues(alpha: 0.85));

    // Mata (cx=22 cy=29.5 r=2.6)
    canvas.drawCircle(
      const Offset(22, 29.5),
      2.6,
      Paint()
        ..color = isDark
            ? const Color(0xD110171B)
            : const Color(0xE6FFFFFF),
    );

    // Gelombang air bawah (M10 49 Q22 44 32 49 T54 49)
    final wavePath = Path()
      ..moveTo(10, 49)
      ..quadraticBezierTo(22, 44, 32, 49)
      ..quadraticBezierTo(42, 54, 54, 49);
    canvas.drawPath(
      wavePath,
      Paint()
        ..color = fg.withValues(alpha: 0.78)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3.0
        ..strokeCap = StrokeCap.round,
    );

    canvas.restore();
  }

  @override
  bool shouldRepaint(covariant _BrandLogoPainter oldDelegate) =>
      oldDelegate.isDark != isDark;
}
