import 'package:material_ui/material_ui.dart';

/// Design token AquaSense V6/V7 — Apple-Inspired Soft Neutral Liquid Glass.
/// Disalin 1:1 dari `public/styles/main.css` & `public/styles/glass.css`.
/// Prinsip utama: ZERO blue/cyan UI tint; gunakan graphite, warm charcoal,
/// mist grey, pearl white, dan warna semantik HANYA untuk status sistem.
abstract final class AppTokens {
  // ── Background tema gelap (Soft Warm-Charcoal & Mist-Graphite) ─────────
  static const bgPrimaryDark = Color(0xFF15181C);
  static const bgSecondaryDark = Color(0xFF1D2126);
  static const bgGradientDarkTop = Color(0xFF21252B);
  static const bgGradientDarkMid = Color(0xFF191D22);
  static const bgGradientDarkBottom = Color(0xFF13161A);
  static const bgGlowDark = Color(0xFF292E35);

  // ── Background tema terang ─────────────────────────────────────────────
  static const bgPrimaryLight = Color(0xFFECEEF0);
  static const bgSecondaryLight = Color(0xFFF5F6F8);
  static const bgGradientLightTop = Color(0xFFF2F3F5);
  static const bgGradientLightMid = Color(0xFFE7E9EC);
  static const bgGradientLightBottom = Color(0xFFDCDFE3);

  // ── Teks netral (ultra-readable, tanpa warna biru paksa) ───────────────
  static const textPrimaryDark = Color(0xF0FFFFFF); // rgba(255,255,255,0.94)
  static const textSecondaryDark = Color(0x9EFFFFFF); // 0.62
  static const textMutedDark = Color(0x70FFFFFF); // 0.44
  static const textPrimaryLight = Color(0xEB121418); // rgba(18,20,24,0.92)
  static const textSecondaryLight = Color(0x94121418); // 0.58
  static const textMutedLight = Color(0x6B121418); // 0.42

  // ── Warna semantik status (HANYA untuk status sistem) ──────────────────
  static const successDark = Color(0xFF7EE4B2);
  static const warningDark = Color(0xFFF4CC7B);
  static const dangerDark = Color(0xFFF79A9A);
  static const successLight = Color(0xFF15803D);
  static const warningLight = Color(0xFFA16207);
  static const dangerLight = Color(0xFFB91C1C);

  // ── Palet natural akuarium (KHUSUS kanvas aquascape, bukan kartu UI) ───
  static const tankRimTop = Color(0xFF182226);
  static const tankRimMid = Color(0xFF1E2C30);
  static const tankRimBottom = Color(0xFF263C41);
  static const tankWater0 = Color(0xFF2C5C62);
  static const tankWater1 = Color(0xFF1E464D);
  static const tankWater2 = Color(0xFF133037);
  static const tankWater3 = Color(0xFF0D2126);
  static const tankWater4 = Color(0xFF091518);
  static const tankFrameBg = Color(0xFF0F171A);
  static const pellet = Color(0xFFDAAE72);

  // ── Material Liquid Glass — Tema Gelap (4 Lapisan Netral) ──────────────
  static const glassSheerFillDark = Color(0x0BFFFFFF); // 0.042
  static const glassSheerBorderDark = Color(0x16FFFFFF); // 0.085

  static const glassClearFillDark = Color(0x11FFFFFF); // 0.068
  static const glassClearHoverDark = Color(0x21FFFFFF); // 0.13
  static const glassClearBorderDark = Color(0x24FFFFFF); // 0.14

  static const glassFrostedFillDark = Color(0x10FFFFFF); // 0.062
  static const glassFrostedBorderDark = Color(0x1DFFFFFF); // 0.115

  static const glassSmokeFillDark = Color(0xB8181B1F); // rgba(24,27,31,0.72)
  static const glassSmokeBorderDark = Color(0x24FFFFFF); // 0.14

  static const glassBorderHoverDark = Color(0x38FFFFFF); // 0.22
  static const glassSpecularTopDark = Color(0x42FFFFFF); // 0.26
  static const glassSpecularBottomDark = Color(0x0CFFFFFF); // 0.045

  // ── Material Liquid Glass — Tema Terang ────────────────────────────────
  static const glassSheerFillLight = Color(0x57FFFFFF); // 0.34
  static const glassSheerBorderLight = Color(0x8FFFFFFF); // 0.56

  static const glassClearFillLight = Color(0x7AFFFFFF); // 0.48
  static const glassClearHoverLight = Color(0xB8FFFFFF); // 0.72
  static const glassClearBorderLight = Color(0xB8FFFFFF); // 0.72

  static const glassFrostedFillLight = Color(0x70FFFFFF); // 0.44
  static const glassFrostedBorderLight = Color(0xADFFFFFF); // 0.68

  static const glassSmokeFillLight = Color(0xD6F8F9FA); // 0.84
  static const glassSmokeBorderLight = Color(0x1714161A); // 0.09

  static const glassBorderHoverLight = Color(0x2914161A); // 0.16
  static const glassSpecularTopLight = Color(0xF0FFFFFF); // 0.94
  static const glassSpecularBottomLight = Color(0x4DFFFFFF); // 0.30

  // ── Radius (dari --radius-* & responsive.css) ──────────────────────────
  static const radiusCard = 28.0;
  static const radiusCardMobile = 22.0;
  static const radiusMd = 18.0;
  static const radiusSm = 14.0;
  static const radiusPill = 999.0;

  // ── Motion (Apple-inspired fluid easing) ───────────────────────────────
  static const easeFluid = Cubic(0.32, 0.72, 0, 1);
  static const easeEnter = Cubic(0.22, 1, 0.36, 1);
  static const durationIn = Duration(milliseconds: 180);
  static const durationOut = Duration(milliseconds: 150);
  static const durationPress = Duration(milliseconds: 100);
  static const durationPage = Duration(milliseconds: 280);

  // ── Tipografi ──────────────────────────────────────────────────────────
  static const trackingTight = -0.03;

  static const sizeMetric = 36.0; // angka sensor tenang & besar (2.25rem)
  static const sizePageTitle = 24.0; // 1.5rem mobile
  static const sizeDisplay = 20.0; // 1.25rem
  static const sizeSection = 16.5; // 1.05rem
  static const sizeBody = 15.5;
  static const sizeBodySm = 14.5;
  static const sizeSm = 13.5;
  static const sizeXs = 12.5;
}
