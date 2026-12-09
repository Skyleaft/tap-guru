import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import 'updater_service.dart';

class UpdateBottomSheet extends ConsumerStatefulWidget {
  const UpdateBottomSheet({super.key, required this.info});

  final AppUpdateInfo info;

  @override
  ConsumerState<UpdateBottomSheet> createState() => _UpdateBottomSheetState();
}

class _UpdateBottomSheetState extends ConsumerState<UpdateBottomSheet> {
  bool _downloading = false;
  double _progress = 0;
  String? _error;

  Future<void> _installUpdate() async {
    setState(() {
      _downloading = true;
      _progress = 0;
      _error = null;
    });
    try {
      await ref.read(updaterServiceProvider).downloadAndInstallApk(
            info: widget.info,
            onProgress: (p) {
              if (mounted) setState(() => _progress = p);
            },
          );
    } catch (e) {
      if (mounted) setState(() => _error = e.toString());
    } finally {
      if (mounted) setState(() => _downloading = false);
    }
  }

  Future<void> _openGithubRelease() async {
    final uri = Uri.parse(widget.info.htmlUrl);
    await launchUrl(uri, mode: LaunchMode.externalApplication);
  }

  @override
  Widget build(BuildContext context) {
    final canDirectApkInstall =
        !kIsWeb && Platform.isAndroid && widget.info.apkDownloadUrl != null;

    return PopScope(
      canPop: !widget.info.forceUpdate,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(24, 20, 24, 28),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              'Pembaruan Tersedia (${widget.info.latestVersion})',
              style: Theme.of(context).textTheme.titleLarge?.copyWith(
                    fontWeight: FontWeight.w700,
                  ),
            ),
            const SizedBox(height: 6),
            Text(
              'Versi terpasang: ${widget.info.currentVersion}'
              '${widget.info.forceUpdate ? " • Wajib diperbarui" : ""}',
              style: Theme.of(context).textTheme.bodySmall,
            ),
            const SizedBox(height: 14),
            ConstrainedBox(
              constraints: const BoxConstraints(maxHeight: 180),
              child: SingleChildScrollView(
                child: Text(widget.info.releaseNotes),
              ),
            ),
            if (_downloading) ...[
              const SizedBox(height: 16),
              LinearProgressIndicator(value: _progress > 0 ? _progress : null),
              const SizedBox(height: 6),
              Text('Mengunduh APK... ${(_progress * 100).toStringAsFixed(0)}%'),
            ],
            if (_error != null) ...[
              const SizedBox(height: 10),
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
            const SizedBox(height: 18),
            if (canDirectApkInstall)
              M3EButton.icon(
                onPressed: _downloading ? null : _installUpdate,
                style: M3EButtonStyle.filled,
                size: M3EButtonSize.lg,
                icon: const Icon(Icons.system_update_rounded),
                label: const Text('Update Sekarang'),
              ),
            const SizedBox(height: 8),
            OutlinedButton.icon(
              onPressed: _openGithubRelease,
              icon: const Icon(Icons.open_in_new_rounded),
              label: const Text('Buka di GitHub Releases'),
            ),
            if (!widget.info.forceUpdate && !_downloading)
              TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: const Text('Nanti Saja'),
              ),
          ],
        ),
      ),
    );
  }
}
