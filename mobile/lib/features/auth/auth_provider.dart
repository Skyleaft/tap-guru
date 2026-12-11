import 'dart:io';

import 'package:dio/dio.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_dotenv/flutter_dotenv.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:google_sign_in/google_sign_in.dart';

import '../../core/config/app_config.dart';
import '../../core/network/dio_client.dart';

class AuthUser {
  const AuthUser({
    required this.id,
    required this.fullName,
    required this.email,
    required this.role,
    required this.canAttend,
    this.nip,
  });

  final String id;
  final String? nip;
  final String fullName;
  final String email;
  final String role;
  final bool canAttend;

  factory AuthUser.fromJson(Map<String, dynamic> json) {
    return AuthUser(
      id: json['id'] as String,
      nip: json['nip'] as String?,
      fullName: json['full_name'] as String,
      email: json['email'] as String,
      role: json['role'] as String,
      canAttend: json['can_attend'] as bool? ?? true,
    );
  }
}

class AuthState {
  const AuthState({
    this.loading = false,
    this.initialized = false,
    this.user,
    this.error,
  });

  final bool loading;
  final bool initialized;
  final AuthUser? user;
  final String? error;

  AuthState copyWith({
    bool? loading,
    bool? initialized,
    AuthUser? user,
    bool clearUser = false,
    String? error,
  }) {
    return AuthState(
      loading: loading ?? this.loading,
      initialized: initialized ?? this.initialized,
      user: clearUser ? null : (user ?? this.user),
      error: error,
    );
  }
}

class AuthNotifier extends Notifier<AuthState> {
  bool _googleInitDone = false;

  @override
  AuthState build() {
    ref.listen<int>(sessionExpiredProvider, (prev, next) {
      if (prev != next) {
        state = const AuthState(loading: false, initialized: true);
      }
    });
    Future.microtask(restoreSession);
    return const AuthState(loading: true);
  }

  Dio get _dio => ref.read(dioProvider);
  TokenStorage get _storage => ref.read(tokenStorageProvider);

  Future<void> _ensureGoogleInit() async {
    if (_googleInitDone) return;
    if (!dotenv.isInitialized && AppConfig.googleServerClientId.isEmpty) {
      try {
        await dotenv.load(fileName: '.env');
      } catch (e) {
        debugPrint('Failed to load .env during Google Sign-In init: $e');
      }
    }
    final serverClientId = AppConfig.googleServerClientId;
    if (serverClientId.isEmpty) {
      throw Exception(
        'GOOGLE_SERVER_CLIENT_ID belum terkonfigurasi. Pastikan mobile/.env '
        'berisi GOOGLE_SERVER_CLIENT_ID (Web Client ID) atau kirimkan via '
        '--dart-define=GOOGLE_SERVER_CLIENT_ID=..., lalu lakukan full rebuild.',
      );
    }
    await GoogleSignIn.instance.initialize(
      serverClientId: serverClientId,
    );
    _googleInitDone = true;
  }

  Future<void> restoreSession() async {
    final accessToken = await _storage.getAccessToken();
    final refreshToken = await _storage.getRefreshToken();
    if ((accessToken == null || accessToken.isEmpty) &&
        (refreshToken == null || refreshToken.isEmpty)) {
      state = state.copyWith(loading: false, initialized: true, clearUser: true);
      return;
    }

    try {
      // If accessToken is expired or missing, Dio's 401 interceptor
      // automatically refreshes via /auth/refresh using the stored refreshToken.
      final resp = await _dio.get<Map<String, dynamic>>('/auth/me');
      final user = AuthUser.fromJson(resp.data!);
      state = state.copyWith(loading: false, initialized: true, user: user);
    } on DioException catch (e) {
      final code = e.response?.statusCode;
      if (code == 401 || code == 403) {
        await _storage.clear();
        state = state.copyWith(loading: false, initialized: true, clearUser: true);
      } else {
        // Transient/network error: keep refresh token so user isn't forced to re-login.
        state = state.copyWith(
          loading: false,
          initialized: true,
          clearUser: true,
          error: extractApiError(e),
        );
      }
    } catch (_) {
      state = state.copyWith(loading: false, initialized: true, clearUser: true);
    }
  }

  Future<void> signInWithGoogle() async {
    state = state.copyWith(loading: true, error: null);
    try {
      await _ensureGoogleInit();
      final account = await GoogleSignIn.instance.authenticate(
        scopeHint: const ['email', 'profile', 'openid'],
      );
      final idToken = account.authentication.idToken;
      if (idToken == null || idToken.isEmpty) {
        throw Exception('Google ID Token tidak tersedia.');
      }

      final resp = await _dio.post<Map<String, dynamic>>(
        '/auth/sso/google',
        data: {
          'id_token': idToken,
          'device_info': kIsWeb ? 'Flutter Web' : Platform.operatingSystem,
        },
      );

      final data = resp.data!;
      await _storage.saveTokens(
        accessToken: data['access_token'] as String,
        refreshToken: data['refresh_token'] as String,
      );

      final user = AuthUser.fromJson(data['user'] as Map<String, dynamic>);
      state = state.copyWith(loading: false, initialized: true, user: user);
    } catch (e) {
      if (_googleInitDone) {
        try {
          await GoogleSignIn.instance.signOut();
        } catch (_) {}
      }
      state = state.copyWith(
        loading: false,
        initialized: true,
        error: extractApiError(e),
      );
    }
  }

  Future<void> signOut() async {
    state = state.copyWith(loading: true);
    try {
      final refreshToken = await _storage.getRefreshToken();
      await _dio.post<void>(
        '/auth/logout',
        data: {'refresh_token': refreshToken},
      );
    } catch (_) {}
    try {
      await _ensureGoogleInit();
      await GoogleSignIn.instance.signOut();
    } catch (_) {}
    await _storage.clear();
    state = const AuthState(loading: false, initialized: true);
  }
}

final authProvider = NotifierProvider<AuthNotifier, AuthState>(AuthNotifier.new);
