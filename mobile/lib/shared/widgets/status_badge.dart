import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Nada warna status (dari `--success/--warning/--danger` di CSS web).
enum StatusTone { success, warning, danger, info, neutral }

/// Warna nada status sesuai tema aktif (gelap/terang).
Color statusColor(BuildContext context, StatusTone tone) {
  final isDark = Theme.of(context).brightness == Brightness.dark;
  return switch (tone) {
    StatusTone.success =>
      isDark ? AppTokens.successDark : AppTokens.successLight,
    StatusTone.warning =>
      isDark ? AppTokens.warningDark : AppTokens.warningLight,
    StatusTone.danger => isDark ? AppTokens.dangerDark : AppTokens.dangerLight,
    StatusTone.info => isDark ? AppTokens.aqua : AppTokens.waterBlue,
    StatusTone.neutral =>
      isDark ? AppTokens.textSecondaryDark : AppTokens.textSecondaryLight,
  };
}

/// Badge pill kecil (`.status-badge`): latar warna 10%, border 28%,
/// titik 6px, teks 13px. Dipakai untuk SIMULASI / ONLINE / USANG / status sensor.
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

  Color colorOf(BuildContext context) => statusColor(context, tone);

  @override
  Widget build(BuildContext context) {
    final color = colorOf(context);
    final style = Theme.of(context).textTheme.labelSmall;

    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.10),
        borderRadius: BorderRadius.circular(AppTokens.radiusPill),
        border: Border.all(color: color.withValues(alpha: 0.28)),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (dot) ...[
            Container(
              width: 6,
              height: 6,
              decoration: BoxDecoration(color: color, shape: BoxShape.circle),
            ),
            const SizedBox(width: 6),
          ],
          Text(
            label,
            style: style?.copyWith(color: color, fontWeight: FontWeight.w500),
          ),
        ],
      ),
    );
  }
}
