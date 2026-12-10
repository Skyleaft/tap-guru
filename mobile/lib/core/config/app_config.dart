import 'package:flutter_dotenv/flutter_dotenv.dart';

class AppConfig {
  static const String _defineApiBaseUrl = String.fromEnvironment('TAVGURU_API_URL');
  static const String _defineGoogleClientId = String.fromEnvironment('GOOGLE_SERVER_CLIENT_ID');
  static const String _defineGithubRepo = String.fromEnvironment('GITHUB_RELEASES_REPO');

  static String? _env(String key) {
    if (!dotenv.isInitialized) return null;
    final val = dotenv.maybeGet(key)?.trim();
    return (val == null || val.isEmpty) ? null : val;
  }

  static String get apiBaseUrl {
    if (_defineApiBaseUrl.isNotEmpty) return _defineApiBaseUrl;
    return _env('TAVGURU_API_URL') ?? 'http://10.0.2.2:8080/api/v1';
  }

  static String get googleServerClientId {
    if (_defineGoogleClientId.isNotEmpty) return _defineGoogleClientId;
    return _env('GOOGLE_SERVER_CLIENT_ID') ??
        _env('GOOGLE_CLIENT_ID') ??
        '';
  }

  static String get defaultGithubRepo {
    if (_defineGithubRepo.isNotEmpty) return _defineGithubRepo;
    return _env('GITHUB_RELEASES_REPO') ?? 'tapguru/tapguru-mobile';
  }
}
