import 'package:flutter_secure_storage/flutter_secure_storage.dart';
import 'package:geolocator/geolocator.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import 'responsive.dart';

const String _kPermissionPromptShownKey = 'tapguru_perm_prompt_shown_v1';

class PermissionPromptStore {
  static const FlutterSecureStorage _storage = FlutterSecureStorage();

  static Future<bool> hasShownPrompt() async {
    try {
      return (await _storage.read(key: _kPermissionPromptShownKey)) == '1';
    } catch (_) {
      return false;
    }
  }

  static Future<void> markPromptShown() async {
    try {
      await _storage.write(key: _kPermissionPromptShownKey, value: '1');
    } catch (_) {}
  }
}

class PermissionsOnboardingSheet extends StatefulWidget {
  const PermissionsOnboardingSheet({
    super.key,
    required this.onRequestNotifications,
    required this.hasNotificationPermission,
  });

  final Future<bool> Function() onRequestNotifications;
  final bool hasNotificationPermission;

  @override
  State<PermissionsOnboardingSheet> createState() =>
      _PermissionsOnboardingSheetState();
}

class _PermissionsOnboardingSheetState
    extends State<PermissionsOnboardingSheet> {
  bool _requesting = false;
  bool _locationGranted = false;
  bool _notifGranted = false;

  @override
  void initState() {
    super.initState();
    _notifGranted = widget.hasNotificationPermission;
    _refreshLocationStatus();
  }

  Future<void> _refreshLocationStatus() async {
    try {
      final perm = await Geolocator.checkPermission();
      if (mounted) {
        setState(() {
          _locationGranted = perm == LocationPermission.always ||
              perm == LocationPermission.whileInUse;
        });
      }
    } catch (_) {}
  }

  Future<void> _allowPermissions() async {
    if (_requesting) return;
    setState(() => _requesting = true);
    try {
      // Request sequentially so Android never stacks two raw OS dialogs at once.
      if (!_notifGranted) {
        final granted = await widget.onRequestNotifications();
        if (mounted) setState(() => _notifGranted = granted);
      }

      if (!_locationGranted) {
        var perm = await Geolocator.checkPermission();
        if (perm == LocationPermission.denied) {
          perm = await Geolocator.requestPermission();
        }
        if (mounted) {
          setState(() {
            _locationGranted = perm == LocationPermission.always ||
                perm == LocationPermission.whileInUse;
          });
        }
      }
    } finally {
      await PermissionPromptStore.markPromptShown();
      if (mounted) {
        setState(() => _requesting = false);
        Navigator.of(context).pop(true);
      }
    }
  }

  Future<void> _skipForNow() async {
    await PermissionPromptStore.markPromptShown();
    if (mounted) {
      Navigator.of(context).pop(false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final isCompact = ResponsiveLayout.isCompact(context);

    return SafeArea(
      top: false,
      child: SingleChildScrollView(
        padding: EdgeInsets.fromLTRB(
          isCompact ? 18 : 24,
          16,
          isCompact ? 18 : 24,
          20 + MediaQuery.viewInsetsOf(context).bottom,
        ),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Center(
              child: Container(
                width: 40,
                height: 4,
                decoration: BoxDecoration(
                  color: colors.outlineVariant,
                  borderRadius: BorderRadius.circular(999),
                ),
              ),
            ),
            const SizedBox(height: 18),
            Row(
              children: [
                Container(
                  width: 44,
                  height: 44,
                  decoration: BoxDecoration(
                    color: colors.primaryContainer,
                    borderRadius: BorderRadius.circular(14),
                  ),
                  child: Icon(
                    Icons.verified_user_rounded,
                    color: colors.onPrimaryContainer,
                  ),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Text(
                    'Aktifkan Izin Penting',
                    style: theme.textTheme.titleLarge?.copyWith(
                      fontWeight: FontWeight.w700,
                    ),
                  ),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text(
              'Agar presensi dan pengumuman sekolah berjalan lancar, TapGuru memerlukan izin berikut:',
              style: theme.textTheme.bodyMedium?.copyWith(
                color: colors.onSurfaceVariant,
                height: 1.4,
              ),
            ),
            const SizedBox(height: 16),
            _PermissionRow(
              icon: Icons.location_on_rounded,
              title: 'Lokasi (GPS)',
              subtitle:
                  'Digunakan untuk memverifikasi kehadiran Anda di area sekolah saat Check-In & Check-Out.',
              granted: _locationGranted,
            ),
            const SizedBox(height: 10),
            _PermissionRow(
              icon: Icons.notifications_active_rounded,
              title: 'Notifikasi',
              subtitle:
                  'Untuk menerima pengumuman broadcast dan status persetujuan cuti/izin secara real-time.',
              granted: _notifGranted,
            ),
            const SizedBox(height: 20),
            M3EButton.icon(
              onPressed: _requesting ? null : _allowPermissions,
              style: M3EButtonStyle.filled,
              size: M3EButtonSize.lg,
              icon: _requesting
                  ? SizedBox(
                      width: 18,
                      height: 18,
                      child: CircularProgressIndicator(
                        strokeWidth: 2,
                        color: colors.onPrimary,
                      ),
                    )
                  : const Icon(Icons.check_circle_outline_rounded),
              label: Text(
                _requesting ? 'Meminta Izin...' : 'Izinkan Sekarang',
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            const SizedBox(height: 8),
            TextButton(
              onPressed: _requesting ? null : _skipForNow,
              child: const Text('Nanti Saja'),
            ),
          ],
        ),
      ),
    );
  }
}

class _PermissionRow extends StatelessWidget {
  const _PermissionRow({
    required this.icon,
    required this.title,
    required this.subtitle,
    required this.granted,
  });

  final IconData icon;
  final String title;
  final String subtitle;
  final bool granted;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;

    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: colors.surfaceContainerLow,
        borderRadius: BorderRadius.circular(16),
        border: Border.all(
          color: granted
              ? colors.primary.withValues(alpha: 0.45)
              : colors.outlineVariant.withValues(alpha: 0.6),
        ),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Container(
            width: 38,
            height: 38,
            decoration: BoxDecoration(
              color: granted
                  ? colors.primaryContainer
                  : colors.secondaryContainer.withValues(alpha: 0.8),
              borderRadius: BorderRadius.circular(12),
            ),
            child: Icon(
              granted ? Icons.check_rounded : icon,
              size: 20,
              color: granted
                  ? colors.onPrimaryContainer
                  : colors.onSecondaryContainer,
            ),
          ),
          const SizedBox(width: 12),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  title,
                  style: theme.textTheme.titleSmall?.copyWith(
                    fontWeight: FontWeight.w700,
                  ),
                ),
                const SizedBox(height: 2),
                Text(
                  subtitle,
                  style: theme.textTheme.bodySmall?.copyWith(
                    color: colors.onSurfaceVariant,
                    height: 1.35,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
