import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// 4 jenis material Liquid Glass netral — 1:1 dengan `public/styles/glass.css`.
enum GlassVariant { sheer, clear, frosted, smoke }

/// Kartu Liquid Glass netral (Apple visionOS / macOS aesthetic):
/// - `BackdropFilter` blur lembut
/// - Latar transparan netral (TIDAK pernah berwarna biru)
/// - Pantulan specular atas halus (garis 1px + cahaya sudut kiri atas, bukan band putih pekat)
/// - Bayangan ambien lembut
class GlassCard extends StatelessWidget {
  const GlassCard({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(20),
    this.radius = AppTokens.radiusCardMobile,
    this.variant,
    this.frosted = false,
    this.smoke = false,
    this.blurSigma,
    this.onTap,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final double radius;
  final GlassVariant? variant;
  final bool frosted;
  final bool smoke;
  final double? blurSigma;
  final VoidCallback? onTap;

  GlassVariant get _resolvedVariant {
    if (variant != null) return variant!;
    if (smoke) return GlassVariant.smoke;
    if (frosted) return GlassVariant.frosted;
    return GlassVariant.frosted;
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final v = _resolvedVariant;

    final (fill, border, sigma, sheenAlpha, shadowAlpha) = switch (v) {
      GlassVariant.sheer => (
        isDark ? AppTokens.glassSheerFillDark : AppTokens.glassSheerFillLight,
        isDark
            ? AppTokens.glassSheerBorderDark
            : AppTokens.glassSheerBorderLight,
        16.0,
        isDark ? 0.045 : 0.30,
        isDark ? 0.12 : 0.04,
      ),
      GlassVariant.clear => (
        isDark ? AppTokens.glassClearFillDark : AppTokens.glassClearFillLight,
        isDark
            ? AppTokens.glassClearBorderDark
            : AppTokens.glassClearBorderLight,
        18.0,
        isDark ? 0.08 : 0.45,
        isDark ? 0.14 : 0.05,
      ),
      GlassVariant.frosted => (
        isDark
            ? AppTokens.glassFrostedFillDark
            : AppTokens.glassFrostedFillLight,
        isDark
            ? AppTokens.glassFrostedBorderDark
            : AppTokens.glassFrostedBorderLight,
        24.0,
        isDark ? 0.07 : 0.42,
        isDark ? 0.18 : 0.06,
      ),
      GlassVariant.smoke => (
        isDark ? AppTokens.glassSmokeFillDark : AppTokens.glassSmokeFillLight,
        isDark
            ? AppTokens.glassSmokeBorderDark
            : AppTokens.glassSmokeBorderLight,
        30.0,
        isDark ? 0.085 : 0.55,
        isDark ? 0.36 : 0.11,
      ),
    };

    final effectiveSigma = blurSigma ?? sigma;
    final borderRadius = BorderRadius.circular(radius);

    Widget content = Container(
      decoration: BoxDecoration(
        color: fill,
        borderRadius: borderRadius,
      ),
      child: Stack(
        children: [
          // Cahaya optik sudut kiri atas yang sangat lembut (meniru ::before di glass.css)
          Positioned.fill(
            child: IgnorePointer(
              child: DecoratedBox(
                decoration: BoxDecoration(
                  borderRadius: borderRadius,
                  gradient: RadialGradient(
                    center: const Alignment(-0.75, -1.0),
                    radius: 1.35,
                    colors: [
                      Colors.white.withValues(alpha: sheenAlpha),
                      Colors.transparent,
                    ],
                    stops: const [0.0, 0.58],
                  ),
                ),
              ),
            ),
          ),
          // Border luar tipis + highlight specular 1px di sisi atas
          Positioned.fill(
            child: IgnorePointer(
              child: CustomPaint(
                painter: _GlassRimPainter(
                  radius: radius,
                  borderColor: border,
                  specularTop: isDark
                      ? AppTokens.glassSpecularTopDark
                      : AppTokens.glassSpecularTopLight,
                  specularBottom: isDark
                      ? AppTokens.glassSpecularBottomDark
                      : AppTokens.glassSpecularBottomLight,
                ),
              ),
            ),
          ),
          Padding(padding: padding, child: child),
        ],
      ),
    );

    if (onTap != null) {
      content = Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: onTap,
          borderRadius: borderRadius,
          splashColor: Colors.white.withValues(alpha: isDark ? 0.08 : 0.16),
          highlightColor: Colors.white.withValues(alpha: isDark ? 0.04 : 0.10),
          child: content,
        ),
      );
    }

    return Container(
      decoration: BoxDecoration(
        borderRadius: borderRadius,
        boxShadow: [
          BoxShadow(
            color: Colors.black.withValues(alpha: shadowAlpha),
            blurRadius: 34,
            offset: const Offset(0, 14),
          ),
        ],
      ),
      child: ClipRRect(
        borderRadius: borderRadius,
        child: BackdropFilter(
          filter: ImageFilter.blur(
            sigmaX: effectiveSigma,
            sigmaY: effectiveSigma,
          ),
          child: content,
        ),
      ),
    );
  }
}

class _GlassRimPainter extends CustomPainter {
  const _GlassRimPainter({
    required this.radius,
    required this.borderColor,
    required this.specularTop,
    required this.specularBottom,
  });

  final double radius;
  final Color borderColor;
  final Color specularTop;
  final Color specularBottom;

  @override
  void paint(Canvas canvas, Size size) {
    final rect = Offset.zero & size;
    final rrect = RRect.fromRectAndRadius(
      rect.deflate(0.5),
      Radius.circular(radius),
    );

    // Hairline border netral
    canvas.drawRRect(
      rrect,
      Paint()
        ..color = borderColor
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.0,
    );

    // Highlight specular 1px pada sisi atas (inset 0 1px 0)
    final topInset = radius.clamp(8.0, size.width * 0.25);
    canvas.drawLine(
      Offset(topInset, 1.0),
      Offset(size.width - topInset, 1.0),
      Paint()
        ..shader = LinearGradient(
          colors: [
            specularTop.withValues(alpha: 0),
            specularTop,
            specularTop.withValues(alpha: 0),
          ],
          stops: const [0.0, 0.5, 1.0],
        ).createShader(Rect.fromLTWH(topInset, 0, size.width - topInset * 2, 2))
        ..strokeWidth = 1.0,
    );

    // Refleksi halus tepi bawah
    canvas.drawLine(
      Offset(topInset, size.height - 1.0),
      Offset(size.width - topInset, size.height - 1.0),
      Paint()
        ..color = specularBottom
        ..strokeWidth = 1.0,
    );
  }

  @override
  bool shouldRepaint(covariant _GlassRimPainter oldDelegate) =>
      oldDelegate.radius != radius ||
      oldDelegate.borderColor != borderColor ||
      oldDelegate.specularTop != specularTop;
}
