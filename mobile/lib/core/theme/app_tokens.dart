import 'package:material_ui/material_ui.dart';

/// Design token AquaSense — disalin 1:1 dari CSS web
/// (`public/styles/main.css`, `glass.css`, `responsive.css`).
/// Ubah di sini saja; jangan hardcode warna/radius di widget.
abstract final class AppTokens {
  // ── Background tema gelap ──────────────────────────────
  static const bgPrimaryDark = Color(0xFF15181C);
  static const bgSecondaryDark = Color(0xFF1D2126);

  /// Titik terang radial-gradient(circle at 50% 32%, #292E35, #15181C 76%).
  static const bgGlowDark = Color(0xFF292E35);

  // ── Background tema terang ─────────────────────────────
  static const bgPrimaryLight = Color(0xFFECEEF0);
  static const bgSecondaryLight = Color(0xFFF5F6F8);
  static const bgGradientLightTop = Color(0xFFF2F3F5);
  static const bgGradientLightMid = Color(0xFFE7E9EC);
  static const bgGradientLightBottom = Color(0xFFDCDFE3);

  // ── Teks ───────────────────────────────────────────────
  static const textPrimaryDark = Color(0xF0FFFFFF); // rgba(255,255,255,0.94)
  static const textSecondaryDark = Color(0x9EFFFFFF); // 0.62
  static const textMutedDark = Color(0x70FFFFFF); // 0.44
  static const textPrimaryLight = Color(0xEB121418); // rgba(18,20,24,0.92)
  static const textSecondaryLight = Color(0x94121418); // 0.58
  static const textMutedLight = Color(0x6B121418); // 0.42

  // ── Warna status (tema gelap / terang) ─────────────────
  static const successDark = Color(0xFF7EE4B2);
  static const warningDark = Color(0xFFF4CC7B);
  static const dangerDark = Color(0xFFF79A9A);
  static const successLight = Color(0xFF15803D);
  static const warningLight = Color(0xFFA16207);
  static const dangerLight = Color(0xFFB91C1C);

  // ── Aksen akuarium (dipakai visual tank & chart) ───────
  static const aqua = Color(0xFF60DDF5); // sian utama
  static const aquaTeal = Color(0xFF54D6C4);
  static const waterBlue = Color(0xFF43BFE8);
  static const deepWater = Color(0xFF0B2D44);
  static const pellet = Color(0xFFE6C280);
  static const pelletDeep = Color(0xFFD8AC6C);

  // ── Kaca (glassmorphism) ───────────────────────────────
  /// .glass-frosted: rgba(255,255,255,0.062) + border 0.115 + blur 26 saturate 165%
  static const glassFrostedFillDark = Color(0x0FFFFFFF); // 0.062
  static const glassFrostedBorderDark = Color(0x1DFFFFFF); // 0.115
  /// .glass-smoke: rgba(24,27,31,0.72) + border 0.14
  static const glassSmokeFillDark = Color(0xB8181B1F); // 0.72
  static const glassSmokeBorderDark = Color(0x24FFFFFF); // 0.14
  /// .glass-sheer (input): rgba(255,255,255,0.042) + border 0.085
  static const glassSheerFillDark = Color(0x0AFFFFFF);
  static const glassSheerBorderDark = Color(0x16FFFFFF);

  /// Hover border (.glass-border-hover): 0.22
  static const glassBorderHoverDark = Color(0x38FFFFFF);

  // ── Kaca tema terang (blok :root[data-theme="light"]) ──
  static const glassSheerFillLight = Color(0x57FFFFFF); // white 0.34
  static const glassSheerBorderLight = Color(0x8FFFFFFF); // white 0.56
  static const glassClearFillLight = Color(0x7AFFFFFF); // white 0.48
  static const glassClearBorderLight = Color(0xB8FFFFFF); // white 0.72
  static const glassFrostedFillLight = Color(0x70FFFFFF); // white 0.44
  static const glassFrostedBorderLight = Color(0xADFFFFFF); // white 0.68
  static const glassSmokeFillLight = Color(0xD6F8F9FA); // #F8F9FA 0.84
  static const glassSmokeBorderLight = Color(0x1714161A); // #14161A 0.09
  static const glassBorderHoverLight = Color(0x2914161A); // #14161A 0.16

  // ── Radius (px, dari --radius-*) ───────────────────────
  static const radiusCard = 28.0; // --radius-card (desktop)
  static const radiusCardMobile = 22.0; // ≤680px di responsive.css
  static const radiusMd = 18.0; // --radius-md
  static const radiusSm = 14.0; // --radius-sm (input)
  static const radiusPill = 999.0; // --radius-pill

  // ── Motion (dari --m-* & --ease-*) ─────────────────────
  static const easeFluid = Cubic(0.32, 0.72, 0, 1); // --ease-fluid
  static const easeEnter = Cubic(0.22, 1, 0.36, 1); // --ease-enter
  static const durationIn = Duration(milliseconds: 180); // --m-in
  static const durationOut = Duration(milliseconds: 150); // --m-out
  static const durationPress = Duration(milliseconds: 100); // --m-press

  // ── Tipografi (skala rem web → px) ─────────────────────
  static const fontBody = 'Geist';
  static const fontMono = 'Geist Mono';
  static const trackingTight = -0.03; // --letter-spacing-tight (-0.03em)

  static const sizeMetric = 31.2; // 1.95rem (nilai sensor besar)
  static const sizePageTitle = 24.0; // 1.5rem
  static const sizeDisplay = 21.6; // 1.35rem
  static const sizeBody = 16.0; // 1rem
  static const sizeBodySm = 15.2; // 0.95rem
  static const sizeSm = 14.0; // 0.875rem
  static const sizeXs = 13.0; // 0.8125rem
}
