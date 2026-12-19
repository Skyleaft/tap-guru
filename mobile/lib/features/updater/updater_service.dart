import 'dart:io';

import 'package:crypto/crypto.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:open_filex/open_filex.dart';
import 'package:package_info_plus/package_info_plus.dart';
import 'package:path_provider/path_provider.dart';

import '../../core/config/app_config.dart';
import '../../core/network/dio_client.dart';

class AppUpdateInfo {
  const AppUpdateInfo({
    required this.currentVersion,
    required this.latestVersion,
    required this.minSupportedVersion,
    required this.forceUpdate,
    required this.releaseNotes,
    required this.htmlUrl,
    this.apkDownloadUrl,
    this.expectedSha256,
  });

  final String currentVersion;
  final String latestVersion;
  final String minSupportedVersion;
  final bool forceUpdate;
  final String releaseNotes;
  final String htmlUrl;
  final String? apkDownloadUrl;
  final String? expectedSha256;
}

class UpdateCheckResult {
  const UpdateCheckResult({
    required this.currentVersion,
    this.latestVersion,
    this.updateInfo,
    this.error,
  });

  final String currentVersion;
  final String? latestVersion;
  final AppUpdateInfo? updateInfo;
  final String? error;

  bool get hasUpdate => updateInfo != null;
}

class UpdaterService {
  UpdaterService(this._apiDio);

  final Dio _apiDio;
  final Dio _externalDio = Dio(
    BaseOptions(
      connectTimeout: const Duration(seconds: 15),
      receiveTimeout: const Duration(minutes: 3),
    ),
  );

  static bool isAllowedGithubDownloadUrl(String url) {
    final uri = Uri.tryParse(url);
    if (uri == null || uri.scheme != 'https') return false;
    final host = uri.host.toLowerCase();
    return host == 'github.com' ||
        host.endsWith('.github.com') ||
        host == 'objects.githubusercontent.com' ||
        host == 'release-assets.githubusercontent.com';
  }

  static int compareSemver(String a, String b) {
    List<int> parseParts(String v) => v
        .replaceFirst(RegExp(r'^[vV]'), '')
        .split('+')[0]
        .split('-')[0]
        .split('.')
        .map((s) => int.tryParse(s) ?? 0)
        .toList();

    final pa = parseParts(a);
    final pb = parseParts(b);
    final len = pa.length > pb.length ? pa.length : pb.length;
    for (var i = 0; i < len; i++) {
      final va = i < pa.length ? pa[i] : 0;
      final vb = i < pb.length ? pb[i] : 0;
      if (va != vb) return va.compareTo(vb);
    }
    return 0;
  }

  Future<AppUpdateInfo?> checkForUpdate() async {
    final res = await checkForUpdateDetailed();
    return res.updateInfo;
  }

  Future<UpdateCheckResult> checkForUpdateDetailed() async {
    String currentVersion = '-';
    try {
      final pkg = await PackageInfo.fromPlatform();
      currentVersion = pkg.version;

      String minSupported = '1.0.0';
      String apiLatestUrl =
          'https://api.github.com/repos/${AppConfig.defaultGithubRepo}/releases/latest';
      String releasesHtmlUrl =
          'https://github.com/${AppConfig.defaultGithubRepo}/releases';

      try {
        final policyResp =
            await _apiDio.get<Map<String, dynamic>>('/mobile/app-version');
        final policy = policyResp.data;
        if (policy != null) {
          minSupported =
              policy['min_supported_version'] as String? ?? minSupported;
          final serverRepo =
              (policy['github_releases_repo'] as String? ?? '').trim();
          final isPlaceholderRepo =
              serverRepo.isEmpty || serverRepo == 'tapguru/tapguru-mobile';
          if (!isPlaceholderRepo) {
            apiLatestUrl =
                policy['github_api_latest_url'] as String? ?? apiLatestUrl;
            releasesHtmlUrl =
                policy['github_releases_url'] as String? ?? releasesHtmlUrl;
          }
        }
      } catch (_) {}

      final ghResp = await _externalDio.get<Map<String, dynamic>>(
        apiLatestUrl,
        options: Options(
          headers: {
            'Accept': 'application/vnd.github+json',
            'User-Agent': 'TapGuru-Mobile/$currentVersion',
          },
        ),
      );
      final gh = ghResp.data;
      if (gh == null) {
        return UpdateCheckResult(
          currentVersion: currentVersion,
          error: 'Respons GitHub Releases kosong.',
        );
      }

      final tag = (gh['tag_name'] as String? ?? '').trim();
      if (tag.isEmpty) {
        return UpdateCheckResult(
          currentVersion: currentVersion,
          error: 'Tag versi terbaru tidak ditemukan di GitHub Releases.',
        );
      }

      final hasNewer = compareSemver(tag, currentVersion) > 0;
      final forceUpdate = compareSemver(currentVersion, minSupported) < 0;
      if (!hasNewer && !forceUpdate) {
        return UpdateCheckResult(
          currentVersion: currentVersion,
          latestVersion: tag,
        );
      }

      final assets = (gh['assets'] as List<dynamic>? ?? [])
          .whereType<Map<String, dynamic>>()
          .toList();

      String? apkUrl;
      String? sha256Hex;
      for (final asset in assets) {
        final name = (asset['name'] as String? ?? '').toLowerCase();
        final dlUrl = asset['browser_download_url'] as String?;
        if (name.endsWith('.apk') &&
            dlUrl != null &&
            isAllowedGithubDownloadUrl(dlUrl)) {
          apkUrl = dlUrl;
          final digest = asset['digest'] as String?;
          if (digest != null && digest.startsWith('sha256:')) {
            sha256Hex = digest.substring(7).trim().toLowerCase();
          }
          break;
        }
      }

      final info = AppUpdateInfo(
        currentVersion: currentVersion,
        latestVersion: tag,
        minSupportedVersion: minSupported,
        forceUpdate: forceUpdate,
        releaseNotes: gh['body'] as String? ?? 'Pembaruan aplikasi tersedia.',
        htmlUrl: gh['html_url'] as String? ?? releasesHtmlUrl,
        apkDownloadUrl: apkUrl,
        expectedSha256: sha256Hex,
      );
      return UpdateCheckResult(
        currentVersion: currentVersion,
        latestVersion: tag,
        updateInfo: info,
      );
    } catch (e) {
      return UpdateCheckResult(
        currentVersion: currentVersion,
        error: extractApiError(e),
      );
    }
  }

  Future<void> downloadAndInstallApk({
    required AppUpdateInfo info,
    required void Function(double progress) onProgress,
  }) async {
    final url = info.apkDownloadUrl;
    if (url == null || !isAllowedGithubDownloadUrl(url)) {
      throw Exception('URL APK resmi GitHub Releases tidak tersedia.');
    }

    final dir = await getTemporaryDirectory();
    final safeTag = info.latestVersion.replaceAll(RegExp(r'[^a-zA-Z0-9._-]'), '_');
    final filePath = '${dir.path}/tapguru-$safeTag.apk';

    await _externalDio.download(
      url,
      filePath,
      onReceiveProgress: (received, total) {
        if (total > 0) {
          onProgress(received / total);
        }
      },
    );

    final file = File(filePath);
    if (!await file.exists()) {
      throw Exception('File APK tidak ditemukan setelah diunduh.');
    }

    if (info.expectedSha256 != null && info.expectedSha256!.isNotEmpty) {
      final bytes = await file.readAsBytes();
      final actual = sha256.convert(bytes).toString().toLowerCase();
      if (actual != info.expectedSha256) {
        await file.delete();
        throw Exception('Verifikasi SHA-256 APK gagal. Unduhan dibatalkan.');
      }
    }

    final result = await OpenFilex.open(
      filePath,
      type: 'application/vnd.android.package-archive',
    );
    if (result.type != ResultType.done) {
      throw Exception('Gagal membuka installer APK: ${result.message}');
    }
  }
}

final updaterServiceProvider = Provider<UpdaterService>(
  (ref) => UpdaterService(ref.read(dioProvider)),
);
