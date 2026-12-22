import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/api_client.dart';
import '../../core/network/aquasense_api.dart';
import '../../core/storage/session_store.dart';
import '../../models/auth.dart';
import '../realtime/realtime_service.dart';

/// Status autentikasi: null = belum login, error = token tidak berlaku /
/// server terjangkau. Dipakai RootGate memilih layar.
final authStatusProvider = FutureProvider<AuthStatus?>((ref) async {
  // HTTP 401 global menaikkan revisi ini setelah sesi lokal dibersihkan.
  ref.watch(sessionRevisionProvider);
  final session = ref.watch(sessionStoreProvider);
  if (!session.isLoggedIn) return null;
  final status = await ref.read(aquasenseApiProvider).authStatus();
  debugPrint('[auth] status: authenticated=${status.authenticated}');
  return status;
});

/// Aksi auth — meniru login()/demo_login()/logout() di api.rs.
class AuthController {
  AuthController(this._ref);

  final Ref _ref;

  /// Login manual; mengembalikan pesan error, atau null jika sukses.
  Future<String?> signIn(String username, String password) =>
      _run(() => _ref.read(aquasenseApiProvider).login(username, password));

  /// Login mode demo (`POST /api/auth/demo`).
  Future<String?> signInDemo() =>
      _run(() => _ref.read(aquasenseApiProvider).demoLogin());

  Future<String?> _run(Future<LoginResponse> Function() action) async {
    try {
      final response = await action();
      debugPrint('[auth] login sukses user=${response.user.username}');
      await _ref.read(sessionStoreProvider).save(response);
      // RootGate memantau provider ini → otomatis masuk ke shell.
      _ref.invalidate(authStatusProvider);
      return null;
    } on ApiFailure catch (e) {
      debugPrint('[auth] login gagal: ${e.message} (HTTP ${e.statusCode})');
      return e.message;
    } catch (e) {
      debugPrint('[auth] login error tak terduga: $e');
      return 'Terjadi kesalahan: $e';
    }
  }

  Future<void> signOut() async {
    // Putuskan WebSocket lebih dulu agar tidak ada event lama yang masuk
    // setelah sesi lokal dihapus.
    _ref.read(realtimeProvider).stop();
    try {
      await _ref.read(aquasenseApiProvider).logout();
    } catch (_) {
      // token mungkin sudah kedaluwarsa — tetap bersihkan sesi lokal
    }
    await _ref.read(sessionStoreProvider).clear();
    _ref.read(sessionRevisionProvider.notifier).state++;
  }
}

final authControllerProvider = Provider<AuthController>(
  (ref) => AuthController(ref),
);
