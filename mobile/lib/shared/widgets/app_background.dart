import 'package:material_ui/material_ui.dart';

import '../../core/theme/app_tokens.dart';

/// Latar belakang aplikasi — meniru gradient CSS web:
/// dark: radial-gradient(circle at 50% 32%, #292E35 0%, #15181C 76%)
/// light: linear-gradient(172deg, #F2F3F5, #E7E9EC 52%, #DCDFE3)
class AppBackground extends StatelessWidget {
  const AppBackground({super.key, required this.child});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;

    final gradient = isDark
        ? const RadialGradient(
            center: Alignment(0, -0.36), // circle at 50% 32%
            radius: 1.15,
            colors: [AppTokens.bgGlowDark, AppTokens.bgPrimaryDark],
            stops: [0, 0.76],
          )
        : const LinearGradient(
            begin: Alignment(0.1, -1), // ≈ 172deg
            end: Alignment(-0.1, 1),
            colors: [
              AppTokens.bgGradientLightTop,
              AppTokens.bgGradientLightMid,
              AppTokens.bgGradientLightBottom,
            ],
            stops: [0, 0.52, 1],
          );

    return DecoratedBox(
      decoration: BoxDecoration(gradient: gradient),
      child: child,
    );
  }
}
