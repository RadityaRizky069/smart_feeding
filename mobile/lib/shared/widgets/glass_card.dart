import 'dart:ui' show ImageFilter;

import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Kartu kaca (`.glass` di web): backdrop blur 26px + saturate 165%,
/// border tipis, highlight specular, radius 22px (mobile).
class GlassCard extends StatelessWidget {
  const GlassCard({
    super.key,
    required this.child,
    this.padding = const EdgeInsets.all(20),
    this.radius = AppTokens.radiusCardMobile,
    this.frosted = false,
    this.smoke = false,
    this.onTap,
  });

  final Widget child;
  final EdgeInsetsGeometry padding;
  final double radius;

  /// `.glass-frosted` — sedikit lebih pekat.
  final bool frosted;

  /// `.glass-smoke` — latar hampir solid (dipakai modal/topbar).
  final bool smoke;

  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;

    final fill = smoke
        ? (isDark
              ? AppTokens.glassSmokeFillDark
              : AppTokens.glassSmokeFillLight)
        : frosted
        ? (isDark
              ? AppTokens.glassFrostedFillDark
              : AppTokens.glassFrostedFillLight)
        : (isDark
              ? const Color(0x11FFFFFF) // --glass-clear-bg 0.068
              : AppTokens.glassClearFillLight);

    final border = smoke
        ? (isDark
              ? AppTokens.glassSmokeBorderDark
              : AppTokens.glassSmokeBorderLight)
        : frosted
        ? (isDark
              ? AppTokens.glassFrostedBorderDark
              : AppTokens.glassFrostedBorderLight)
        : (isDark
              ? const Color(0x24FFFFFF) // --glass-clear-border 0.14
              : AppTokens.glassClearBorderLight);

    final borderRadius = BorderRadius.circular(radius);

    final card = ClipRRect(
      borderRadius: borderRadius,
      child: BackdropFilter(
        filter: ImageFilter.blur(sigmaX: 26, sigmaY: 26),
        child: Container(
          padding: padding,
          decoration: BoxDecoration(
            color: fill,
            borderRadius: borderRadius,
            border: Border.all(color: border),
            gradient: LinearGradient(
              begin: Alignment.topCenter,
              end: Alignment.bottomCenter,
              // --glass-specular-top/bottom: highlight tepi atas kaca
              colors: [
                Colors.white.withValues(alpha: isDark ? 0.26 : 0.94),
                Colors.white.withValues(alpha: isDark ? 0.045 : 0.30),
              ],
              stops: const [0, 0.14],
            ),
            boxShadow: [
              BoxShadow(
                color: Colors.black.withValues(alpha: isDark ? 0.22 : 0.08),
                blurRadius: 32,
                offset: const Offset(0, 10),
              ),
            ],
          ),
          child: child,
        ),
      ),
    );

    if (onTap == null) return card;

    return Material(
      color: Colors.transparent,
      child: InkWell(onTap: onTap, borderRadius: borderRadius, child: card),
    );
  }
}
