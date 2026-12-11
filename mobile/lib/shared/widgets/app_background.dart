import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Latar belakang atmosfer Apple-Inspired Soft Warm-Charcoal & Mist-Silver —
/// meniru `.ambient-backdrop` & `.ambient-scene-svg` di web agar permukaan
/// Liquid Glass membiaskan kedalaman dan cahaya halus di belakangnya.
class AppBackground extends StatelessWidget {
  const AppBackground({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    return Stack(
      fit: StackFit.expand,
      children: [
        Positioned.fill(
          child: CustomPaint(painter: _AmbientBackdropPainter(isDark: isDark)),
        ),
        child,
      ],
    );
  }
}

class _AmbientBackdropPainter extends CustomPainter {
  const _AmbientBackdropPainter({required this.isDark});

  final bool isDark;

  @override
  void paint(Canvas canvas, Size size) {
    final rect = Offset.zero & size;

    // 1. Base linear gradient (172deg)
    final baseGrad = LinearGradient(
      begin: const Alignment(-0.15, -1.0),
      end: const Alignment(0.15, 1.0),
      colors: isDark
          ? const [
              AppTokens.bgGradientDarkTop,
              AppTokens.bgGradientDarkMid,
              AppTokens.bgGradientDarkBottom,
            ]
          : const [
              AppTokens.bgGradientLightTop,
              AppTokens.bgGradientLightMid,
              AppTokens.bgGradientLightBottom,
            ],
      stops: const [0.0, 0.48, 1.0],
    );
    canvas.drawRect(rect, Paint()..shader = baseGrad.createShader(rect));

    // 2. Soft top-left luminous glow (24%, 6%)
    final glow1Center = Offset(size.width * 0.24, size.height * 0.06);
    final glow1Radius = size.longestSide * 0.62;
    canvas.drawCircle(
      glow1Center,
      glow1Radius,
      Paint()
        ..shader = RadialGradient(
          colors: isDark
              ? const [
                  Color(0x29FFFFFF), // rgba(255,255,255,0.16)
                  Color(0x0DD2D6DC),
                  Color(0x0015181C),
                ]
              : const [
                  Color(0xF2FFFFFF),
                  Color(0x66FFFFFF),
                  Color(0x00ECEEF0),
                ],
          stops: const [0.0, 0.42, 1.0],
        ).createShader(Rect.fromCircle(center: glow1Center, radius: glow1Radius)),
    );

    // 3. Soft upper-right warm pearl glow (84%, 16%)
    final glow2Center = Offset(size.width * 0.84, size.height * 0.16);
    final glow2Radius = size.longestSide * 0.54;
    canvas.drawCircle(
      glow2Center,
      glow2Radius,
      Paint()
        ..shader = RadialGradient(
          colors: isDark
              ? const [Color(0x21F2EEE8), Color(0x0015181C)]
              : const [Color(0xB8E2E4E8), Color(0x00ECEEF0)],
        ).createShader(Rect.fromCircle(center: glow2Center, radius: glow2Radius)),
    );

    // 4. Lower atmospheric mist lift (54%, 96%)
    final glow3Center = Offset(size.width * 0.54, size.height * 0.96);
    final glow3Radius = size.longestSide * 0.58;
    canvas.drawCircle(
      glow3Center,
      glow3Radius,
      Paint()
        ..shader = RadialGradient(
          colors: isDark
              ? const [Color(0x26767C84), Color(0x0013161A)]
              : const [Color(0x66CFD4DA), Color(0x00DCDFE3)],
        ).createShader(Rect.fromCircle(center: glow3Center, radius: glow3Radius)),
    );

    // 5. Subtle optical glass light ribbons (meniru ambient-scene-svg di web)
    final ribbonPaint = Paint()
      ..style = PaintingStyle.stroke
      ..strokeCap = StrokeCap.round
      ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 18);

    final path1 = Path()
      ..moveTo(-size.width * 0.08, size.height * 0.18)
      ..quadraticBezierTo(
        size.width * 0.42,
        size.height * 0.04,
        size.width * 1.08,
        size.height * 0.24,
      );
    canvas.drawPath(
      path1,
      ribbonPaint
        ..color = isDark ? const Color(0x14FFFFFF) : const Color(0x45FFFFFF)
        ..strokeWidth = 28,
    );

    final path2 = Path()
      ..moveTo(-size.width * 0.06, size.height * 0.72)
      ..quadraticBezierTo(
        size.width * 0.52,
        size.height * 0.56,
        size.width * 1.06,
        size.height * 0.80,
      );
    canvas.drawPath(
      path2,
      ribbonPaint
        ..color = isDark ? const Color(0x0DFFFFFF) : const Color(0x33FFFFFF)
        ..strokeWidth = 34,
    );
  }

  @override
  bool shouldRepaint(covariant _AmbientBackdropPainter oldDelegate) =>
      oldDelegate.isDark != isDark;
}
