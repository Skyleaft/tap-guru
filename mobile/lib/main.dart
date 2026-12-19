import 'dart:ui';

import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter_dotenv/flutter_dotenv.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:geolocator/geolocator.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import 'core/notifications/push_service.dart';
import 'core/theme/app_theme.dart';
import 'core/ui/permissions_sheet.dart';
import 'core/ui/responsive.dart';
import 'features/attendance/attendance_provider.dart';
import 'features/attendance/attendance_tab.dart';
import 'features/auth/auth_provider.dart';
import 'features/auth/login_screen.dart';
import 'features/calendar/calendar_tab.dart';
import 'features/leaves/leaves_provider.dart';
import 'features/leaves/leaves_tab.dart';
import 'features/logs/logs_tab.dart';
import 'features/notifications/notifications_provider.dart';
import 'features/notifications/notifications_screen.dart';
import 'features/updater/update_sheet.dart';
import 'features/updater/updater_service.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  FirebaseMessaging.onBackgroundMessage(firebaseMessagingBackgroundHandler);
  try {
    await dotenv.load(fileName: '.env');
  } catch (e) {
    // Fallback ke --dart-define / default jika .env tidak tersedia
    debugPrint('Failed to load .env: $e');
  }
  runApp(const ProviderScope(child: TapGuruApp()));
}

class TapGuruApp extends ConsumerWidget {
  const TapGuruApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final auth = ref.watch(authProvider);

    return M3EMaterialApp(
      title: 'TapGuru',
      debugShowCheckedModeBanner: false,
      data: TapGuruTheme.buildExpressiveTheme(),
      theme: TapGuruTheme.buildLightMaterialTheme(),
      darkTheme: TapGuruTheme.buildDarkMaterialTheme(),
      autoTheming: true,
      dynamicColoring: true,
      home: !auth.initialized
          ? const Scaffold(body: Center(child: CircularProgressIndicator()))
          : auth.user == null
              ? const LoginScreen()
              : const TapGuruHomeShell(),
    );
  }
}

class TapGuruHomeShell extends ConsumerStatefulWidget {
  const TapGuruHomeShell({super.key});

  @override
  ConsumerState<TapGuruHomeShell> createState() => _TapGuruHomeShellState();
}

class _TapGuruHomeShellState extends ConsumerState<TapGuruHomeShell>
    with WidgetsBindingObserver {
  int _tabIndex = 0;
  bool _updateSheetOpen = false;
  bool _checkingUpdate = false;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _initPushAndUpdater();
    });
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed && mounted) {
      ref.read(notificationsProvider.notifier).load();
      _checkUpdateSilently();
    }
  }

  Future<void> _initPushAndUpdater() async {
    final pushService = ref.read(pushNotificationServiceProvider);

    // Initialize listeners & notification channel silently without firing
    // raw OS popups on first open.
    await pushService.initialize(
      promptPermission: false,
      onMessageReceived: () {
        if (mounted) {
          ref.read(notificationsProvider.notifier).load();
        }
      },
      onDeepLink: (data) {
        if (!mounted) return;
        ref.read(notificationsProvider.notifier).load();
        final type = data['notif_type'] as String?;
        if (type == 'LEAVE_REVIEW') {
          final leaveId = data['leave_id'] as String?;
          ref.read(leavesProvider.notifier).highlightLeave(leaveId);
          setState(() => _tabIndex = 3);
        } else if (type == 'BROADCAST') {
          _openInbox();
        }
      },
    );

    await _maybeShowPermissionOnboarding(pushService);
    await pushService.syncDeviceToken();

    // Run update check after permission onboarding so two bottom sheets never
    // collide on first launch.
    await _checkUpdateSilently();
  }

  Future<void> _maybeShowPermissionOnboarding(
    PushNotificationService pushService,
  ) async {
    if (!mounted) return;
    final alreadyShown = await PermissionPromptStore.hasShownPrompt();
    if (alreadyShown) return;

    final notifGranted = await pushService.areNotificationsGranted();
    var locGranted = false;
    try {
      final locPerm = await Geolocator.checkPermission();
      locGranted = locPerm == LocationPermission.always ||
          locPerm == LocationPermission.whileInUse;
    } catch (_) {}

    if (notifGranted && locGranted) {
      await PermissionPromptStore.markPromptShown();
      return;
    }
    if (!mounted) return;

    await showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => PermissionsOnboardingSheet(
        hasNotificationPermission: notifGranted,
        onRequestNotifications: pushService.requestNotificationPermission,
      ),
    );

    if (mounted) {
      ref.read(attendanceProvider.notifier).refreshDistance(
            promptPermission: false,
          );
    }
  }

  Future<void> _showUpdateSheet(AppUpdateInfo info) async {
    if (!mounted || _updateSheetOpen) return;
    _updateSheetOpen = true;
    try {
      await showModalBottomSheet<void>(
        context: context,
        isDismissible: !info.forceUpdate,
        enableDrag: !info.forceUpdate,
        isScrollControlled: true,
        useSafeArea: true,
        builder: (_) => UpdateBottomSheet(info: info),
      );
    } finally {
      _updateSheetOpen = false;
    }
  }

  Future<void> _checkUpdateSilently() async {
    if (_updateSheetOpen || _checkingUpdate) return;
    _checkingUpdate = true;
    try {
      final updateInfo = await ref.read(updaterServiceProvider).checkForUpdate();
      if (updateInfo != null && mounted) {
        await _showUpdateSheet(updateInfo);
      }
    } finally {
      _checkingUpdate = false;
    }
  }

  Future<void> _checkUpdateManually() async {
    if (_checkingUpdate) return;
    _checkingUpdate = true;
    final navigator = Navigator.of(context, rootNavigator: true);

    showDialog<void>(
      context: context,
      barrierDismissible: false,
      useRootNavigator: true,
      builder: (dialogContext) => AlertDialog(
        content: Row(
          children: [
            const SizedBox(
              width: 24,
              height: 24,
              child: CircularProgressIndicator(strokeWidth: 2.5),
            ),
            const SizedBox(width: 18),
            Expanded(
              child: Text(
                'Memeriksa versi terbaru...',
                style: Theme.of(dialogContext).textTheme.bodyMedium,
              ),
            ),
          ],
        ),
      ),
    );

    UpdateCheckResult result;
    try {
      result = await ref.read(updaterServiceProvider).checkForUpdateDetailed();
    } finally {
      _checkingUpdate = false;
      if (navigator.mounted && navigator.canPop()) {
        navigator.pop();
      }
    }

    if (!mounted) return;
    if (result.updateInfo != null) {
      await _showUpdateSheet(result.updateInfo!);
      return;
    }

    await showDialog<void>(
      context: context,
      builder: (dialogContext) {
        final hasError = result.error != null;
        return AlertDialog(
          title: Text(hasError ? 'Gagal Memeriksa Pembaruan' : 'Aplikasi Sudah Terbaru'),
          content: Text(
            hasError
                ? 'Versi saat ini: v${result.currentVersion}\n\n${result.error}'
                : 'Anda sudah menggunakan versi terbaru (v${result.currentVersion}'
                    '${result.latestVersion != null ? " / rilis ${result.latestVersion}" : ""}).',
          ),
          actions: [
            TextButton(
              onPressed: () => Navigator.of(dialogContext).pop(),
              child: const Text('Tutup'),
            ),
          ],
        );
      },
    );
  }

  void _openInbox() {
    Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => NotificationsScreen(
          onOpenLeaveDeepLink: (leaveId) {
            ref.read(leavesProvider.notifier).highlightLeave(leaveId);
            if (mounted) setState(() => _tabIndex = 3);
          },
        ),
      ),
    );
  }

  Future<void> _handleSignOut() async {
    final navigator = Navigator.of(context, rootNavigator: true);
    showDialog<void>(
      context: context,
      barrierDismissible: false,
      useRootNavigator: true,
      builder: (dialogContext) => PopScope(
        canPop: false,
        child: AlertDialog(
          content: Row(
            children: [
              const SizedBox(
                width: 24,
                height: 24,
                child: CircularProgressIndicator(strokeWidth: 2.5),
              ),
              const SizedBox(width: 18),
              Expanded(
                child: Text(
                  'Sedang keluar...',
                  style: Theme.of(dialogContext).textTheme.bodyMedium,
                ),
              ),
            ],
          ),
        ),
      ),
    );

    try {
      await ref.read(authProvider.notifier).signOut();
    } finally {
      if (navigator.mounted && navigator.canPop()) {
        navigator.pop();
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final auth = ref.watch(authProvider);
    final unreadCount = ref.watch(notificationsProvider).unreadCount;

    return Scaffold(
      extendBody: true,
      appBar: AppBar(
        title: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text(
              'TapGuru',
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            if (auth.user != null)
              Text(
                auth.user!.fullName,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Theme.of(context).textTheme.labelSmall,
              ),
          ],
        ),
        actions: [
          IconButton(
            tooltip: 'Cek Pembaruan',
            onPressed: _checkUpdateManually,
            icon: const Icon(Icons.system_update_rounded),
          ),
          IconButton(
            tooltip: 'Notifikasi',
            onPressed: _openInbox,
            icon: Badge(
              isLabelVisible: unreadCount > 0,
              label: Text(unreadCount.toString()),
              child: const Icon(Icons.notifications_outlined),
            ),
          ),
          IconButton(
            tooltip: 'Keluar',
            onPressed: auth.loading ? null : _handleSignOut,
            icon: const Icon(Icons.logout_rounded),
          ),
        ],
      ),
      body: IndexedStack(
        index: _tabIndex,
        children: const [
          AttendanceTab(),
          LogsTab(),
          CalendarTab(),
          LeavesTab(),
        ],
      ),
      bottomNavigationBar: _FloatingGlassNavBar(
        selectedIndex: _tabIndex,
        onDestinationSelected: (idx) => setState(() => _tabIndex = idx),
      ),
    );
  }
}

class _FloatingGlassNavBar extends StatelessWidget {
  const _FloatingGlassNavBar({
    required this.selectedIndex,
    required this.onDestinationSelected,
  });

  final int selectedIndex;
  final ValueChanged<int> onDestinationSelected;

  static const _items = [
    (
      icon: Icons.fingerprint_outlined,
      selectedIcon: Icons.fingerprint_rounded,
      label: 'Absensi',
    ),
    (
      icon: Icons.history_outlined,
      selectedIcon: Icons.history_rounded,
      label: 'Riwayat',
    ),
    (
      icon: Icons.calendar_month_outlined,
      selectedIcon: Icons.calendar_month_rounded,
      label: 'Kalender',
    ),
    (
      icon: Icons.event_note_outlined,
      selectedIcon: Icons.event_note_rounded,
      label: 'Izin',
    ),
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final isDark = theme.brightness == Brightness.dark;

    final isCompact = ResponsiveLayout.isCompact(context);
    final sidePadding = isCompact ? 12.0 : 20.0;

    return SafeArea(
      top: false,
      child: Padding(
        padding: EdgeInsets.fromLTRB(sidePadding, 0, sidePadding, 12),
        child: Align(
          alignment: Alignment.bottomCenter,
          heightFactor: 1,
          child: ConstrainedBox(
            constraints: const BoxConstraints(
              maxWidth: ResponsiveLayout.navBarMaxWidth,
            ),
            child: Container(
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(28),
                boxShadow: [
                  BoxShadow(
                    color: colors.shadow.withValues(alpha: isDark ? 0.35 : 0.14),
                    blurRadius: 24,
                    offset: const Offset(0, 10),
                  ),
                ],
              ),
              child: ClipRRect(
                borderRadius: BorderRadius.circular(28),
                child: BackdropFilter(
                  filter: ImageFilter.blur(sigmaX: 20, sigmaY: 20),
                  child: Container(
                    constraints: const BoxConstraints(minHeight: 64),
                    padding: EdgeInsets.symmetric(
                      horizontal: isCompact ? 6 : 8,
                      vertical: 6,
                    ),
                    decoration: BoxDecoration(
                      color: colors.surfaceContainerHigh.withValues(
                        alpha: isDark ? 0.65 : 0.75,
                      ),
                      borderRadius: BorderRadius.circular(28),
                      border: Border.all(
                        color: isDark
                            ? Colors.white.withValues(alpha: 0.14)
                            : Colors.white.withValues(alpha: 0.65),
                        width: 1.1,
                      ),
                    ),
                    child: IntrinsicHeight(
                      child: Row(
                        children: [
                          for (var i = 0; i < _items.length; i++)
                            Expanded(
                              child: _GlassNavItem(
                                icon: _items[i].icon,
                                selectedIcon: _items[i].selectedIcon,
                                label: _items[i].label,
                                selected: selectedIndex == i,
                                onTap: () => onDestinationSelected(i),
                              ),
                            ),
                        ],
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}

class _GlassNavItem extends StatelessWidget {
  const _GlassNavItem({
    required this.icon,
    required this.selectedIcon,
    required this.label,
    required this.selected,
    required this.onTap,
  });

  final IconData icon;
  final IconData selectedIcon;
  final String label;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;

    return Semantics(
      selected: selected,
      button: true,
      label: label,
      child: InkWell(
        onTap: onTap,
        borderRadius: BorderRadius.circular(22),
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 220),
          curve: Curves.easeOutCubic,
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 6),
          decoration: BoxDecoration(
            color: selected
                ? colors.primaryContainer.withValues(alpha: 0.85)
                : Colors.transparent,
            borderRadius: BorderRadius.circular(22),
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              Icon(
                selected ? selectedIcon : icon,
                size: 22,
                color: selected
                    ? colors.onPrimaryContainer
                    : colors.onSurfaceVariant,
              ),
              const SizedBox(height: 2),
              Text(
                label,
                maxLines: 1,
                softWrap: false,
                overflow: TextOverflow.ellipsis,
                style: theme.textTheme.labelSmall?.copyWith(
                  fontWeight: selected ? FontWeight.w700 : FontWeight.w500,
                  color: selected
                      ? colors.onPrimaryContainer
                      : colors.onSurfaceVariant,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
