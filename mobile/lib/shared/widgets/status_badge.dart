import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Nada warna status (1:1 dengan `--success/--warning/--danger` di CSS web).
/// Catatan: `info` bersifat netral perak/mutiara seperti `.badge-info` web (tanpa biru neon).
enum StatusTone { success, warning, danger, info, neutral }

Color statusColor(BuildContext context, StatusTone tone) {
  final isDark = Theme.of(context).brightness == Brightness.dark;
  return switch (tone) {
    StatusTone.success =>
      isDark ? AppTokens.successDark : AppTokens.successLight,
    StatusTone.warning =>
      isDark ? AppTokens.warningDark : AppTokens.warningLight,
    StatusTone.danger => isDark ? AppTokens.dangerDark : AppTokens.dangerLight,
    StatusTone.info =>
      isDark ? AppTokens.textPrimaryDark : AppTokens.textPrimaryLight,
    StatusTone.neutral =>
      isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight,
  };
}

/// Pil kaca bening yang tenang (`.badge` di `public/styles/main.css`).
class StatusBadge extends StatelessWidget {
  const StatusBadge({
    super.key,
    required this.label,
    this.tone = StatusTone.neutral,
    this.dot = true,
  });

  final String label;
  final StatusTone tone;
  final bool dot;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final color = statusColor(context, tone);
    final borderColor = switch (tone) {
      StatusTone.success => color.withValues(alpha: 0.26),
      StatusTone.warning => color.withValues(alpha: 0.28),
      StatusTone.danger => color.withValues(alpha: 0.30),
      StatusTone.info || StatusTone.neutral =>
        isDark ? const Color(0x1EFFFFFF) : const Color(0x1E121418),
    };
    final bgColor = isDark
        ? const Color(0x0EFFFFFF)
        : const Color(0x52FFFFFF);

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 5),
      decoration: BoxDecoration(
        color: bgColor,
        borderRadius: BorderRadius.circular(AppTokens.radiusPill),
        border: Border.all(color: borderColor),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (dot) ...[
            Container(
              width: 6.5,
              height: 6.5,
              decoration: BoxDecoration(color: color, shape: BoxShape.circle),
            ),
            const SizedBox(width: 6),
          ],
          Text(
            label,
            style: TextStyle(
              fontSize: 12.2,
              fontWeight: FontWeight.w500,
              color: color,
              height: 1.15,
            ),
          ),
        ],
      ),
    );
  }
}

/// Indikator status inline tanpa kotak (`.status-inline` di Overview web) —
/// hanya titik halus + teks semantik tenang.
class InlineStatus extends StatelessWidget {
  const InlineStatus({
    super.key,
    required this.label,
    this.tone = StatusTone.success,
  });

  final String label;
  final StatusTone tone;

  @override
  Widget build(BuildContext context) {
    final color = statusColor(context, tone);
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        Container(
          width: 6.5,
          height: 6.5,
          decoration: BoxDecoration(color: color, shape: BoxShape.circle),
        ),
        const SizedBox(width: 7),
        Text(
          label,
          style: TextStyle(
            fontSize: 12.8,
            fontWeight: FontWeight.w500,
            color: color,
            height: 1.2,
          ),
        ),
      ],
    );
  }
}
