import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../config/app_config.dart';
import '../storage/session_store.dart';

/// Kegagalan API dengan pesan siap tampil — meniru `parse_response()`
/// di frontend/src/api.rs (error backend punya `{error, code}`).
class ApiFailure implements Exception {
  const ApiFailure(this.message, {this.statusCode, this.code});

  final String message;
  final int? statusCode;
  final String? code;

  @override
  String toString() => message;
}

/// Satu-satunya titik akses jaringan aplikasi (Dio).
/// - menambahkan header `Authorization: Bearer <token>` otomatis
/// - mengubah error Dio/HTTP menjadi [ApiFailure] berbahasa Indonesia
class ApiClient {
  ApiClient({
    required SessionStore store,
    required String baseUrl,
    this.onUnauthorized,
  }) : _session = store,
       _dio = Dio(
         BaseOptions(
           baseUrl: baseUrl,
           connectTimeout: AppConfig.connectTimeout,
           receiveTimeout: AppConfig.receiveTimeout,
           responseType: ResponseType.json,
         ),
       ) {
    _dio.interceptors.add(
      InterceptorsWrapper(
        onRequest: (options, handler) {
          final token = _session.token;
          if (token != null) {
            options.headers['Authorization'] = 'Bearer $token';
          }
          handler.next(options);
        },
      ),
    );
  }

  final SessionStore _session;
  final Future<void> Function()? onUnauthorized;
  final Dio _dio;

  /// GET; hasil berupa `Map` (objek JSON).
  Future<Map<String, dynamic>> get(
    String path, {
    Map<String, dynamic>? query,
  }) async =>
      _asMap(await _guard(_dio.get<dynamic>(path, queryParameters: query)));

  /// GET; hasil berupa `List` (mis. /api/logs).
  Future<List<Map<String, dynamic>>> getList(
    String path, {
    Map<String, dynamic>? query,
  }) async {
    final data = await _guard(_dio.get<dynamic>(path, queryParameters: query));
    return data is List
        ? data.whereType<Map<String, dynamic>>().toList()
        : const [];
  }

  Future<Map<String, dynamic>> post(String path, {Object? body}) async =>
      _asMap(await _guard(_dio.post<dynamic>(path, data: body)));

  Future<Map<String, dynamic>> put(String path, {Object? body}) async =>
      _asMap(await _guard(_dio.put<dynamic>(path, data: body)));

  Future<Map<String, dynamic>> delete(String path) async =>
      _asMap(await _guard(_dio.delete<dynamic>(path)));

  // ── Internals ──────────────────────────────────────────

  Future<dynamic> _guard(Future<Response<dynamic>> future) async {
    try {
      return (await future).data;
    } on DioException catch (e) {
      final failure = _toFailure(e);
      if (failure.statusCode == 401 &&
          !_isAuthEndpoint(e.requestOptions.path)) {
        // Sesi kedaluwarsa/ditolak server: bersihkan token lokal dan biarkan
        // RootGate kembali ke LoginPage melalui sessionRevisionProvider.
        try {
          await onUnauthorized?.call();
        } catch (_) {
          // tetap lempar error 401 yang ramah pengguna
        }
        throw const ApiFailure(
          'Sesi login berakhir. Silakan masuk kembali.',
          statusCode: 401,
        );
      }
      throw failure;
    }
  }

  bool _isAuthEndpoint(String path) =>
      path.contains('/api/auth/login') || path.contains('/api/auth/demo');

  ApiFailure _toFailure(DioException e) {
    final status = e.response?.statusCode;
    final data = e.response?.data;

    // Error format backend: {"error": "...", "code": "..."}
    if (data is Map && data['error'] is String) {
      return ApiFailure(
        data['error'] as String,
        statusCode: status,
        code: data['code']?.toString(),
      );
    }

    return switch (e.type) {
      DioExceptionType.connectionTimeout ||
      DioExceptionType.sendTimeout ||
      DioExceptionType.receiveTimeout ||
      DioExceptionType.connectionError => ApiFailure(
        'Koneksi ke server gagal: ${e.message ?? 'timeout'}',
      ),
      DioExceptionType.badResponse => ApiFailure(
        'Permintaan gagal (HTTP $status)',
        statusCode: status,
      ),
      _ => ApiFailure('Koneksi ke server gagal: ${e.message ?? e.type.name}'),
    };
  }

  Map<String, dynamic> _asMap(dynamic data) {
    if (data is Map<String, dynamic>) return data;
    if (data is Map) return data.cast<String, dynamic>();
    return const {};
  }
}

/// Provider [ApiClient] — dibangun ulang jika base URL berubah.
final apiClientProvider = Provider<ApiClient>((ref) {
  return ApiClient(
    store: ref.watch(sessionStoreProvider),
    baseUrl: ref.watch(baseUrlProvider),
    onUnauthorized: () async {
      await ref.read(sessionStoreProvider).clear();
      ref.read(sessionRevisionProvider.notifier).state++;
    },
  );
});
