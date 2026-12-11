import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Sakelar Apple-style fluid (`.switch` di `public/styles/main.css`):
/// 50×29px, trek transparan netral saat nonaktif, emerald lembut saat aktif,
/// knob putih dengan bayangan halus dan transisi 240ms.
class LiquidSwitch extends StatelessWidget {
  const LiquidSwitch({
    super.key,
    required this.value,
    required this.onChanged,
    this.semanticLabel,
  });

  final bool value;
  final ValueChanged<bool>? onChanged;
  final String? semanticLabel;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final enabled = onChanged != null;

    final trackColor = value
        ? (isDark
              ? const Color(0x5C7EE4B2) // rgba(126,228,178,0.36)
              : const Color(0xC715803D))
        : (isDark
              ? const Color(0x1AFFFFFF) // rgba(255,255,255,0.10)
              : const Color(0x1E121418));

    final borderColor = value
        ? (isDark
              ? const Color(0x737EE4B2)
              : const Color(0xD915803D))
        : (isDark
              ? const Color(0x24FFFFFF)
              : const Color(0x22121418));

    return Semantics(
      toggled: value,
      enabled: enabled,
      label: semanticLabel,
      child: GestureDetector(
        onTap: enabled ? () => onChanged!(!value) : null,
        behavior: HitTestBehavior.opaque,
        child: Opacity(
          opacity: enabled ? 1.0 : 0.42,
          child: AnimatedContainer(
            duration: const Duration(milliseconds: 240),
            curve: AppTokens.easeFluid,
            width: 50,
            height: 29,
            padding: const EdgeInsets.all(3),
            decoration: BoxDecoration(
              color: trackColor,
              borderRadius: BorderRadius.circular(AppTokens.radiusPill),
              border: Border.all(color: borderColor),
            ),
            child: AnimatedAlign(
              duration: const Duration(milliseconds: 240),
              curve: AppTokens.easeFluid,
              alignment: value ? Alignment.centerRight : Alignment.centerLeft,
              child: Container(
                width: 21,
                height: 21,
                decoration: BoxDecoration(
                  color: Colors.white,
                  shape: BoxShape.circle,
                  boxShadow: [
                    BoxShadow(
                      color: Colors.black.withValues(alpha: 0.22),
                      blurRadius: 6,
                      offset: const Offset(0, 2),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
