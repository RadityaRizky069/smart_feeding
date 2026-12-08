import 'package:material_ui/material_ui.dart';

import 'app_tokens.dart';

/// ThemeData gelap & terang AquaSense.
/// Komponen mengikuti spec CSS web (tombol pill, input radius 14,
/// kartu radius 22 mobile, teks berat 400/500 + tracking ketat).
/// Warna status (success/warning/danger) diambil dari [AppTokens]
/// langsung di widget, bukan dari ColorScheme.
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

    final colorScheme =
        ColorScheme.fromSeed(
          seedColor: isDark ? AppTokens.aqua : AppTokens.waterBlue,
          brightness: brightness,
        ).copyWith(
          surface: isDark
              ? AppTokens.bgSecondaryDark
              : AppTokens.bgSecondaryLight,
          onSurface: textPrimary,
          onSurfaceVariant: textSecondary,
          outline: isDark
              ? AppTokens.glassFrostedBorderDark
              : const Color(0x1F121418),
          outlineVariant: isDark
              ? AppTokens.glassSheerBorderDark
              : const Color(0x14121418),
          error: isDark ? AppTokens.dangerDark : AppTokens.dangerLight,
        );

    final baseText = TextStyle(
      fontFamily: AppTokens.fontBody,
      fontWeight: FontWeight.w500,
      letterSpacing: AppTokens.sizeBody * AppTokens.trackingTight,
      height: 1.5,
      color: textPrimary,
    );

    return ThemeData(
      useMaterial3: true,
      brightness: brightness,
      colorScheme: colorScheme,
      scaffoldBackgroundColor: isDark
          ? AppTokens.bgPrimaryDark
          : AppTokens.bgPrimaryLight,
      splashFactory: InkSparkle.splashFactory,
      textTheme: TextTheme(
        // Nilai sensor besar (1.95rem)
        displaySmall: baseText.copyWith(
          fontSize: AppTokens.sizeMetric,
          height: 1.1,
          letterSpacing: AppTokens.sizeMetric * AppTokens.trackingTight,
        ),
        // Judul halaman (1.5rem)
        headlineSmall: baseText.copyWith(
          fontSize: AppTokens.sizePageTitle,
          height: 1.2,
          letterSpacing: AppTokens.sizePageTitle * AppTokens.trackingTight,
        ),
        // Judul kartu (1.35rem)
        titleLarge: baseText.copyWith(
          fontSize: AppTokens.sizeDisplay,
          height: 1.25,
          letterSpacing: AppTokens.sizeDisplay * AppTokens.trackingTight,
        ),
        titleMedium: baseText.copyWith(fontSize: AppTokens.sizeBody),
        titleSmall: baseText.copyWith(fontSize: AppTokens.sizeSm),
        bodyLarge: baseText.copyWith(
          fontSize: AppTokens.sizeBody,
          fontWeight: FontWeight.w400,
        ),
        bodyMedium: baseText.copyWith(
          fontSize: AppTokens.sizeBodySm,
          fontWeight: FontWeight.w400,
        ),
        bodySmall: baseText.copyWith(
          fontSize: AppTokens.sizeSm,
          fontWeight: FontWeight.w400,
          color: textSecondary,
        ),
        labelLarge: baseText.copyWith(fontSize: 14.7),
        labelMedium: baseText.copyWith(fontSize: AppTokens.sizeXs),
        labelSmall: baseText.copyWith(
          fontSize: AppTokens.sizeXs,
          color: textMuted,
        ),
      ),
      appBarTheme: AppBarTheme(
        backgroundColor: Colors.transparent,
        elevation: 0,
        scrolledUnderElevation: 0,
        surfaceTintColor: Colors.transparent,
        titleTextStyle: baseText.copyWith(
          fontSize: AppTokens.sizePageTitle,
          letterSpacing: AppTokens.sizePageTitle * AppTokens.trackingTight,
        ),
        iconTheme: IconThemeData(color: textPrimary),
      ),
      inputDecorationTheme: InputDecorationTheme(
        isDense: true,
        filled: true,
        fillColor: isDark
            ? AppTokens.glassSheerFillDark
            : const Color(0x66FFFFFF),
        contentPadding: const EdgeInsets.symmetric(
          horizontal: 15,
          vertical: 12,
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
        floatingLabelStyle: baseText.copyWith(color: textSecondary),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassSheerBorderDark
                : const Color(0x1F121418),
          ),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassSheerBorderDark
                : const Color(0x1F121418),
          ),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusSm),
          borderSide: BorderSide(
            color: isDark
                ? AppTokens.glassBorderHoverDark
                : const Color(0x4D121418),
          ),
        ),
      ),
      navigationBarTheme: NavigationBarThemeData(
        height: 68,
        elevation: 0,
        backgroundColor: isDark
            ? AppTokens.glassSmokeFillDark
            : const Color(0xB3FFFFFF),
        surfaceTintColor: Colors.transparent,
        indicatorColor: (isDark ? AppTokens.aqua : AppTokens.waterBlue)
            .withValues(alpha: 0.16),
        labelBehavior: NavigationDestinationLabelBehavior.alwaysShow,
        iconTheme: WidgetStateProperty.resolveWith(
          (states) => IconThemeData(
            color: states.contains(WidgetState.selected)
                ? (isDark ? AppTokens.aqua : AppTokens.waterBlue)
                : textSecondary,
            size: 24,
          ),
        ),
        labelTextStyle: WidgetStateProperty.resolveWith(
          (states) => baseText.copyWith(
            fontSize: AppTokens.sizeXs,
            color: states.contains(WidgetState.selected)
                ? textPrimary
                : textSecondary,
          ),
        ),
      ),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: isDark
            ? AppTokens.glassSmokeFillDark
            : const Color(0xF2181B1F),
        contentTextStyle: baseText.copyWith(
          fontSize: AppTokens.sizeSm,
          fontWeight: FontWeight.w400,
        ),
        behavior: SnackBarBehavior.floating,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(AppTokens.radiusMd),
        ),
      ),
      dividerTheme: DividerThemeData(
        color: isDark
            ? AppTokens.glassFrostedBorderDark
            : const Color(0x14121418),
        thickness: 1,
        space: 1,
      ),
      progressIndicatorTheme: const ProgressIndicatorThemeData(
        color: AppTokens.aqua,
      ),
      pageTransitionsTheme: const PageTransitionsTheme(
        builders: {
          TargetPlatform.android: PredictiveBackPageTransitionsBuilder(),
        },
      ),
    );
  }
}
