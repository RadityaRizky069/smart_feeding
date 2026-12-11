import 'dart:ui' show FontFeature;

import 'package:material_ui/material_ui.dart';

import 'app_tokens.dart';

/// ThemeData gelap & terang AquaSense V6/V7.
/// Murni Apple-inspired Neutral Liquid Glass (tanpa tint biru/cyan Material 3).
abstract final class AppTheme {
  static ThemeData dark() => _build(Brightness.dark);
  static ThemeData light() => _build(Brightness.light);

  static ThemeData _build(Brightness brightness) {
    final isDark = brightness == Brightness.dark;

    final textPrimary = isDark
        ? AppTokens.textPrimaryDark
        : AppTokens.textPrimaryLight;
    final textSecondary = isDark
        ? AppTokens.textSecondaryDark
        : AppTokens.textSecondaryLight;
    final textMuted = isDark
        ? AppTokens.textMutedDark
        : AppTokens.textMutedLight;

    // Skema warna murni netral — tidak memakai seed biru/cyan.
    final colorScheme = isDark
        ? const ColorScheme.dark(
            primary: Color(0xF0FFFFFF),
            onPrimary: Color(0xFF15181C),
            secondary: Color(0xB8FFFFFF),
            onSecondary: Color(0xFF15181C),
            surface: AppTokens.bgSecondaryDark,
            onSurface: AppTokens.textPrimaryDark,
            onSurfaceVariant: AppTokens.textSecondaryDark,
            outline: AppTokens.glassFrostedBorderDark,
            outlineVariant: AppTokens.glassSheerBorderDark,
            error: AppTokens.dangerDark,
            onError: Color(0xFF15181C),
          )
        : const ColorScheme.light(
            primary: Color(0xEB121418),
            onPrimary: Color(0xFFFFFFFF),
            secondary: Color(0x94121418),
            onSecondary: Color(0xFFFFFFFF),
            surface: AppTokens.bgSecondaryLight,
            onSurface: AppTokens.textPrimaryLight,
            onSurfaceVariant: AppTokens.textSecondaryLight,
            outline: Color(0x1F121418),
            outlineVariant: Color(0x14121418),
            error: AppTokens.dangerLight,
            onError: Color(0xFFFFFFFF),
          );

    final baseText = TextStyle(
      fontWeight: FontWeight.w500,
      letterSpacing: AppTokens.sizeBody * AppTokens.trackingTight,
      height: 1.45,
      color: textPrimary,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: brightness,
      colorScheme: colorScheme,
      scaffoldBackgroundColor: Colors.transparent,
      splashFactory: InkRipple.splashFactory,
      textTheme: TextTheme(
        // Angka sensor besar yang tenang (font-weight 400 + tabular numerals seperti web .metric-reading)
        displaySmall: baseText.copyWith(
          fontSize: AppTokens.sizeMetric,
          fontWeight: FontWeight.w400,
          height: 1.05,
          letterSpacing: -1.4,
          fontFeatures: const [FontFeature.tabularFigures()],
        ),
        // Judul halaman (.page-title)
        headlineSmall: baseText.copyWith(
          fontSize: AppTokens.sizePageTitle,
          fontWeight: FontWeight.w500,
          height: 1.18,
          letterSpacing: -0.75,
        ),
        // Judul kartu / dialog
        titleLarge: baseText.copyWith(
          fontSize: AppTokens.sizeDisplay,
          fontWeight: FontWeight.w500,
          height: 1.25,
          letterSpacing: -0.5,
        ),
        titleMedium: baseText.copyWith(
          fontSize: AppTokens.sizeSection,
          fontWeight: FontWeight.w500,
          letterSpacing: -0.3,
        ),
        titleSmall: baseText.copyWith(
          fontSize: AppTokens.sizeBodySm,
          fontWeight: FontWeight.w500,
          letterSpacing: -0.2,
        ),
        bodyLarge: baseText.copyWith(
          fontSize: AppTokens.sizeBody,
          fontWeight: FontWeight.w400,
          letterSpacing: -0.1,
        ),
        bodyMedium: baseText.copyWith(
          fontSize: AppTokens.sizeBodySm,
          fontWeight: FontWeight.w400,
          letterSpacing: -0.1,
        ),
        bodySmall: baseText.copyWith(
          fontSize: AppTokens.sizeSm,
          fontWeight: FontWeight.w400,
          letterSpacing: 0,
          color: textSecondary,
        ),
        labelLarge: baseText.copyWith(
          fontSize: 14.5,
          fontWeight: FontWeight.w500,
        ),
        labelMedium: baseText.copyWith(
          fontSize: AppTokens.sizeXs,
          fontWeight: FontWeight.w500,
          letterSpacing: 0.1,
          color: textSecondary,
        ),
        labelSmall: baseText.copyWith(
          fontSize: 12.0,
          fontWeight: FontWeight.w400,
          letterSpacing: 0.1,
          color: textMuted,
        ),
      ),
      appBarTheme: AppBarTheme(
        backgroundColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        surfaceTintColor: Colors.transparent,
        titleTextStyle: baseText.copyWith(
          fontSize: 17.5,
          fontWeight: FontWeight.w500,
          letterSpacing: -0.35,
        ),
        iconTheme: IconThemeData(color: textPrimary),
      ),
      inputDecorationTheme: InputDecorationTheme(
        isDense: true,
        filled: true,
        fillColor: isDark
            ? AppTokens.glassSheerFillDark
            : AppTokens.glassSheerFillLight,
        contentPadding: const EdgeInsets.symmetric(
          horizontal: 15,
          vertical: 13,
        ),
        hintStyle: baseText.copyWith(
          fontSize: AppTokens.sizeBodySm,
          fontWeight: FontWeight.w400,
          color: textMuted,
        ),
        labelStyle: baseText.copyWith(
          fontSize: AppTokens.sizeSm,
          fontWeight: FontWeight.w400,
          color: textSecondary,
        ),
        floatingLabelStyle: baseText.copyWith(
          fontSize: AppTokens.sizeXs,
          color: textSecondary,
        ),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassClearBorderDark
                : AppTokens.glassClearBorderLight,
          ),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassClearBorderDark
                : const Color(0x22121418),
          ),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassBorderHoverDark
                : const Color(0x52121418),
            width: 1.25,
          ),
        ),
      ),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: Colors.transparent,
        elevation: 0,
        contentTextStyle: baseText.copyWith(
          fontSize: AppTokens.sizeSm,
          fontWeight: FontWeight.w400,
        ),
        behavior: SnackBarBehavior.floating,
      ),
      dividerTheme: DividerThemeData(
        color: isDark
            ? const Color(0x14FFFFFF)
            : const Color(0x14121418),
        thickness: 1,
        space: 1,
      ),
      progressIndicatorTheme: ProgressIndicatorThemeData(
        color: isDark ? const Color(0xE0FFFFFF) : const Color(0xB8121418),
        linearTrackColor: isDark
            ? const Color(0x14FFFFFF)
            : const Color(0x14121418),
      ),
      pageTransitionsTheme: const PageTransitionsTheme(
        builders: {
          TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
        },
      ),
    );
  }
}
