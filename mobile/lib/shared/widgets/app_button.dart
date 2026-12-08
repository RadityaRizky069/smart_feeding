import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Varian tombol — spec `.btn` di `public/styles/glass.css`:
/// pill radius, min-height 44 (sm: 38), blur 12 saturate 145%,
/// teks 14.7px berat 500, hover angkat 1px, active scale 0.975.
enum AppButtonVariant { normal, primary, danger, ghost }

class AppButton extends StatelessWidget {
  const AppButton({
    super.key,
    required this.label,
    this.icon,
    this.variant = AppButtonVariant.normal,
    this.small = false,
    this.expand = false,
    this.onPressed,
  });

  final String label;
  final IconData? icon;
  final AppButtonVariant variant;
  final bool small;

  /// Lebar penuh (untuk form login & aksi utama).
  final bool expand;

  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final enabled = onPressed != null;

    final height = small ? 38.0 : 44.0;
    final horizontal = small ? 16.0 : 20.0;
    final fontSize = small ? 14.0 : 14.7;

    // Warna dasar per varian (dark / light).
    final (fill, border, textColor, shadowAlpha) = switch (variant) {
      AppButtonVariant.normal => (
        isDark ? const Color(0x11FFFFFF) : AppTokens.glassClearFillLight,
        isDark ? const Color(0x24FFFFFF) : AppTokens.glassClearBorderLight,
        isDark ? AppTokens.textPrimaryDark : AppTokens.textPrimaryLight,
        isDark ? 0.12 : 0.06,
      ),
      AppButtonVariant.primary => (
        Colors.transparent, // diisi gradient .btn-primary
        isDark ? const Color(0x3DFFFFFF) : Colors.white,
        isDark ? AppTokens.textPrimaryDark : AppTokens.textPrimaryLight,
        isDark ? 0.12 : 0.10,
      ),
      AppButtonVariant.danger => (
        (isDark ? AppTokens.dangerDark : AppTokens.dangerLight).withValues(
          alpha: 0.10,
        ),
        (isDark ? AppTokens.dangerDark : AppTokens.dangerLight).withValues(
          alpha: 0.28,
        ),
        isDark ? AppTokens.dangerDark : AppTokens.dangerLight,
        0.0,
      ),
      AppButtonVariant.ghost => (
        Colors.transparent,
        Colors.transparent,
        isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight,
        0.0,
      ),
    };

    final gradient = variant == AppButtonVariant.primary
        ? LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: [
              Colors.white.withValues(alpha: isDark ? 0.18 : 0.88),
              Colors.white.withValues(alpha: isDark ? 0.09 : 0.64),
            ],
          )
        : null;

    final content = Row(
      mainAxisSize: MainAxisSize.min,
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        if (icon != null) ...[
          Icon(icon, size: small ? 16 : 18, color: textColor),
          const SizedBox(width: 8),
        ],
        Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            fontSize: fontSize,
            fontWeight: FontWeight.w500,
            height: 1.2,
            letterSpacing: fontSize * AppTokens.trackingTight,
            color: textColor,
          ),
        ),
      ],
    );

    final borderRadius = BorderRadius.circular(AppTokens.radiusPill);

    final child = Container(
      height: height,
      padding: EdgeInsets.symmetric(horizontal: horizontal),
      decoration: BoxDecoration(
        color: fill,
        gradient: gradient,
        borderRadius: borderRadius,
        border: Border.all(color: border),
        boxShadow: shadowAlpha > 0
            ? [
                BoxShadow(
                  color: Colors.black.withValues(alpha: shadowAlpha),
                  blurRadius: 20,
                  offset: const Offset(0, 6),
                ),
              ]
            : null,
      ),
      child: Center(widthFactor: 1, child: content),
    );

    final button = Opacity(
      opacity: enabled ? 1 : 0.4,
      child: Material(
        color: Colors.transparent,
        child: InkWell(
          onTap: onPressed,
          borderRadius: borderRadius,
          child: child,
        ),
      ),
    );

    if (expand) {
      return SizedBox(width: double.infinity, child: button);
    }
    return button;
  }
}
