import 'package:flutter_riverpod/flutter_riverpod.dart';

/// Konfigurasi koneksi aplikasi.
abstract final class AppConfig {
  /// Default untuk **Android emulator** — 10.0.2.2 menunjuk mesin host.
  /// Backend lokal memakai port 8081 (lihat `.env`: AQUASENSE_PORT).
  ///
  /// - Emulator: `http://10.0.2.2:8081`
  /// - HP fisik (satu Wi-Fi dengan PC): `http://<IP-PC>:8081`
  ///   (backend harus dijalankan dengan AQUASENSE_HOST=0.0.0.0)
  static const defaultBaseUrl = 'http://10.0.2.2:8081';

  static const connectTimeout = Duration(seconds: 10);
  static const receiveTimeout = Duration(seconds: 15);

  /// URL WebSocket dari base URL REST — pola sama dengan `ws_url()`
  /// di frontend/src/ws.rs (`ws(s)://host/ws`).
  static String wsUrl(String baseUrl) {
    final u = Uri.tryParse(baseUrl);
    if (u == null) return 'ws://10.0.2.2:8081/ws';
    final scheme = u.scheme == 'https' ? 'wss' : 'ws';
    return Uri(
      scheme: scheme,
      host: u.host.isEmpty ? '10.0.2.2' : u.host,
      port: u.hasPort ? u.port : (scheme == 'wss' ? 443 : 80),
      path: '/ws',
    ).toString();
  }
}

/// Base URL aktif (default dari [AppConfig.defaultBaseUrl]).
/// Halaman Pengaturan akan menimpa nilai ini.
final baseUrlProvider = StateProvider<String>((_) => AppConfig.defaultBaseUrl);
