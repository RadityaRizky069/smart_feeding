import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../models/auth.dart';

/// Penyimpanan sesi login (token Bearer + profil) di SharedPreferences.
/// Token diambil interceptor jaringan setiap request.
class SessionStore {
  SessionStore(this._prefs);

  static const _kToken = 'aq_auth_token';
  static const _kExpiresAt = 'aq_auth_expires_at';
  static const _kUser = 'aq_auth_user';
  static const _kBaseUrl = 'aq_base_url';
  static const _kTheme = 'aq_theme';
  static const _kReduceMotion = 'aq_reduce_motion';

  final SharedPreferences _prefs;

  /// Baca base URL tersimpan — dipakai `main()` sebelum ProviderScope ada.
  static String? readBaseUrl(SharedPreferences prefs) {
    final v = prefs.getString(_kBaseUrl);
    return (v == null || v.isEmpty) ? null : v;
  }

  static String readTheme(SharedPreferences prefs) =>
      prefs.getString(_kTheme) ?? 'dark';

  static bool readReduceMotion(SharedPreferences prefs) =>
      prefs.getBool(_kReduceMotion) ?? false;

  /// Simpan base URL pilihan pengguna agar tetap dipakai setelah restart.
  Future<void> saveBaseUrl(String url) => _prefs.setString(_kBaseUrl, url);

  Future<void> saveTheme(String theme) => _prefs.setString(_kTheme, theme);

  Future<void> saveReduceMotion(bool reduce) =>
      _prefs.setBool(_kReduceMotion, reduce);

  String? get token {
    final t = _prefs.getString(_kToken);
    return (t == null || t.isEmpty) ? null : t;
  }

  bool get isLoggedIn => token != null;

  UserProfile? get user {
    final raw = _prefs.getString(_kUser);
    if (raw == null) return null;
    try {
      final decoded = jsonDecode(raw);
      if (decoded is Map<String, dynamic>) {
        return UserProfile.fromJson(decoded);
      }
    } catch (_) {
      // data korup → anggap belum login
    }
    return null;
  }

  DateTime? get expiresAt {
    final raw = _prefs.getString(_kExpiresAt);
    return raw == null ? null : DateTime.tryParse(raw);
  }

  Future<void> save(LoginResponse response) async {
    await _prefs.setString(_kToken, response.token);
    if (response.expiresAt != null) {
      await _prefs.setString(
        _kExpiresAt,
        response.expiresAt!.toIso8601String(),
      );
    }
    await _prefs.setString(
      _kUser,
      jsonEncode({
        'id': response.user.id,
        'username': response.user.username,
        'display_name': response.user.displayName,
        'email': response.user.email,
        'role': response.user.role,
      }),
    );
  }

  Future<void> clear() async {
    await _prefs.remove(_kToken);
    await _prefs.remove(_kExpiresAt);
    await _prefs.remove(_kUser);
  }
}

/// Di-override di `main()` setelah `SharedPreferences.getInstance()`.
final sessionStoreProvider = Provider<SessionStore>(
  (ref) => throw UnimplementedError(
    'sessionStoreProvider harus di-override di main()',
  ),
);

/// Dinaikkan saat sesi lokal dibersihkan paksa (mis. HTTP 401) agar
/// `authStatusProvider`/RootGate langsung kembali ke halaman login.
final sessionRevisionProvider = StateProvider<int>((_) => 0);
