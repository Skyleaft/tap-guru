import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import '../config/app_config.dart';

class TokenStorage {
  static const _accessKey = 'tapguru_access_token';
  static const _refreshKey = 'tapguru_refresh_token';

  final FlutterSecureStorage _storage = const FlutterSecureStorage();

  Future<String?> getAccessToken() => _storage.read(key: _accessKey);
  Future<String?> getRefreshToken() => _storage.read(key: _refreshKey);

  Future<void> saveTokens({
    required String accessToken,
    required String refreshToken,
  }) async {
    await _storage.write(key: _accessKey, value: accessToken);
    await _storage.write(key: _refreshKey, value: refreshToken);
  }

  Future<void> clear() async {
    await _storage.delete(key: _accessKey);
    await _storage.delete(key: _refreshKey);
  }
}

final tokenStorageProvider = Provider<TokenStorage>((ref) => TokenStorage());

/// Emits an incrementing counter whenever refresh token is rejected (401/403)
/// so AuthNotifier can transition back to LoginScreen mid-session.
class SessionExpiredNotifier extends Notifier<int> {
  @override
  int build() => 0;

  void notifyExpired() => state = state + 1;
}

final sessionExpiredProvider = NotifierProvider<SessionExpiredNotifier, int>(
  SessionExpiredNotifier.new,
);

final dioProvider = Provider<Dio>((ref) {
  final storage = ref.read(tokenStorageProvider);
  final dio = Dio(
    BaseOptions(
      baseUrl: AppConfig.apiBaseUrl,
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(seconds: 20),
      headers: {'Accept': 'application/json'},
    ),
  );

  final refreshDio = Dio(
    BaseOptions(
      baseUrl: AppConfig.apiBaseUrl,
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(seconds: 15),
      headers: {'Accept': 'application/json'},
    ),
  );

  // Single-flight lock so concurrent 401 responses share one /auth/refresh call
  // and do not race on rotated refresh tokens.
  Future<String?>? refreshInFlight;

  Future<String?> refreshAccessToken() {
    final existing = refreshInFlight;
    if (existing != null) return existing;

    final future = () async {
      final refreshToken = await storage.getRefreshToken();
      if (refreshToken == null || refreshToken.isEmpty) {
        return null;
      }

      try {
        final resp = await refreshDio.post<Map<String, dynamic>>(
          '/auth/refresh',
          data: {'refresh_token': refreshToken},
        );
        final data = resp.data;
        if (data != null &&
            data['access_token'] is String &&
            data['refresh_token'] is String) {
          final newAccess = data['access_token'] as String;
          final newRefresh = data['refresh_token'] as String;
          await storage.saveTokens(
            accessToken: newAccess,
            refreshToken: newRefresh,
          );
          return newAccess;
        }
      } on DioException catch (e) {
        final code = e.response?.statusCode;
        if (code == 401 || code == 403) {
          await storage.clear();
          ref.read(sessionExpiredProvider.notifier).notifyExpired();
        }
      } catch (_) {
        // Keep stored tokens on transient/network errors.
      }
      return null;
    }();

    refreshInFlight = future.whenComplete(() {
      refreshInFlight = null;
    });
    return refreshInFlight!;
  }

  bool isNonRefreshableAuthPath(String path) {
    return path == '/auth/refresh' ||
        path == '/auth/login' ||
        path == '/auth/logout' ||
        path.startsWith('/auth/sso/');
  }

  dio.interceptors.add(
    InterceptorsWrapper(
      onRequest: (options, handler) async {
        final token = await storage.getAccessToken();
        if (token != null && token.isNotEmpty) {
          options.headers['Authorization'] = 'Bearer $token';
        }
        handler.next(options);
      },
      onError: (error, handler) async {
        final status = error.response?.statusCode;
        final path = error.requestOptions.path;
        final alreadyRetried = error.requestOptions.extra['_retried'] == true;

        if (status == 401 && !alreadyRetried && !isNonRefreshableAuthPath(path)) {
          final newAccess = await refreshAccessToken();
          if (newAccess != null && newAccess.isNotEmpty) {
            final opts = error.requestOptions;
            opts.extra['_retried'] = true;
            opts.headers['Authorization'] = 'Bearer $newAccess';
            try {
              final retried = await dio.fetch<dynamic>(opts);
              return handler.resolve(retried);
            } on DioException catch (retryErr) {
              return handler.next(retryErr);
            }
          }
        }
        handler.next(error);
      },
    ),
  );

  return dio;
});

String extractApiError(Object error) {
  if (error is DioException) {
    final data = error.response?.data;
    if (data is Map<String, dynamic>) {
      final err = data['error'];
      if (err is Map<String, dynamic> && err['message'] is String) {
        return err['message'] as String;
      }
    }
    return error.message ?? 'Gagal terhubung ke server TapGuru.';
  }
  return error.toString();
}
