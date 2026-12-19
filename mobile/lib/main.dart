import 'dart:ui';

import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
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
  bool _navVisible = true;
  late final PageController _pageController;
  bool _updateSheetOpen = false;
  bool _checkingUpdate = false;

  static const _tabTitles = ['Absensi', 'Riwayat', 'Kalender', 'Izin'];

  @override
  void initState() {
    super.initState();
    _pageController = PageController(initialPage: _tabIndex);
    WidgetsBinding.instance.addObserver(this);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _initPushAndUpdater();
    });
  }

  @override
  void dispose() {
    _pageController.dispose();
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  void _goToTab(int idx, {bool animate = true}) {
    if (!mounted) return;
    if (!_navVisible) {
      setState(() => _navVisible = true);
    }
    if (_tabIndex == idx) return;
    HapticFeedback.selectionClick();
    setState(() => _tabIndex = idx);
    if (_pageController.hasClients) {
      if (animate) {
        _pageController.animateToPage(
          idx,
          duration: const Duration(milliseconds: 300),
          curve: Curves.easeOutCubic,
        );
      } else {
        _pageController.jumpToPage(idx);
      }
    }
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
          _goToTab(3);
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
            _goToTab(3);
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
    final notifState = ref.watch(notificationsProvider);
    final unreadCount = notifState.unreadCount;
    final unreadLeaveCount = notifState.items
        .where((n) => !n.isRead && n.notifType == 'LEAVE_REVIEW')
        .length;
    final activeTabLabel = _tabTitles[_tabIndex];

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
            AnimatedSwitcher(
              duration: const Duration(milliseconds: 220),
              transitionBuilder: (child, animation) => FadeTransition(
                opacity: animation,
                child: child,
              ),
              child: Text(
                auth.user != null
                    ? '${auth.user!.fullName} • $activeTabLabel'
                    : activeTabLabel,
                key: ValueKey('${auth.user?.id}-$activeTabLabel'),
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: Theme.of(context).textTheme.labelSmall?.copyWith(
                      color: Theme.of(context).colorScheme.onSurfaceVariant,
                    ),
              ),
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
      body: NotificationListener<UserScrollNotification>(
        onNotification: (notification) {
          if (notification.metrics.axis == Axis.vertical) {
            if (notification.direction == ScrollDirection.reverse &&
                _navVisible) {
              setState(() => _navVisible = false);
            } else if (notification.direction == ScrollDirection.forward &&
                !_navVisible) {
              setState(() => _navVisible = true);
            }
          }
          return false;
        },
        child: PageView(
          controller: _pageController,
          onPageChanged: (idx) {
            if (_tabIndex != idx || !_navVisible) {
              HapticFeedback.selectionClick();
              setState(() {
                _tabIndex = idx;
                _navVisible = true;
              });
            }
          },
          children: const [
            _KeepAlivePage(child: AttendanceTab()),
            _KeepAlivePage(child: LogsTab()),
            _KeepAlivePage(child: CalendarTab()),
            _KeepAlivePage(child: LeavesTab()),
          ],
        ),
      ),
      bottomNavigationBar: IgnorePointer(
        ignoring: !_navVisible,
        child: AnimatedSlide(
          offset: _navVisible ? Offset.zero : const Offset(0, 1.35),
          duration: const Duration(milliseconds: 260),
          curve: Curves.easeOutCubic,
          child: AnimatedOpacity(
            opacity: _navVisible ? 1 : 0,
            duration: const Duration(milliseconds: 200),
            child: _FloatingGlassNavBar(
              selectedIndex: _tabIndex,
              leaveBadgeCount: unreadLeaveCount,
              onDestinationSelected: _goToTab,
            ),
          ),
        ),
      ),
    );
  }
}

class _KeepAlivePage extends StatefulWidget {
  const _KeepAlivePage({required this.child});

  final Widget child;

  @override
  State<_KeepAlivePage> createState() => _KeepAlivePageState();
}

class _KeepAlivePageState extends State<_KeepAlivePage>
    with AutomaticKeepAliveClientMixin {
  @override
  bool get wantKeepAlive => true;

  @override
  Widget build(BuildContext context) {
    super.build(context);
    return widget.child;
  }
}

class _FloatingGlassNavBar extends StatelessWidget {
  const _FloatingGlassNavBar({
    required this.selectedIndex,
    required this.leaveBadgeCount,
    required this.onDestinationSelected,
  });

  final int selectedIndex;
  final int leaveBadgeCount;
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
                borderRadius: BorderRadius.circular(999),
                boxShadow: [
                  BoxShadow(
                    color: colors.shadow.withValues(alpha: isDark ? 0.38 : 0.16),
                    blurRadius: 28,
                    offset: const Offset(0, 12),
                  ),
                ],
              ),
              child: ClipRRect(
                borderRadius: BorderRadius.circular(999),
                child: BackdropFilter(
                  filter: ImageFilter.blur(sigmaX: 24, sigmaY: 24),
                  child: Container(
                    constraints: const BoxConstraints(minHeight: 62),
                    padding: EdgeInsets.symmetric(
                      horizontal: isCompact ? 6 : 8,
                      vertical: 6,
                    ),
                    decoration: BoxDecoration(
                      color: colors.surfaceContainerHigh.withValues(
                        alpha: isDark ? 0.68 : 0.78,
                      ),
                      borderRadius: BorderRadius.circular(999),
                      border: Border.all(
                        color: isDark
                            ? Colors.white.withValues(alpha: 0.16)
                            : Colors.white.withValues(alpha: 0.72),
                        width: 1.1,
                      ),
                    ),
                    child: Row(
                      mainAxisAlignment: MainAxisAlignment.spaceBetween,
                      children: [
                        for (var i = 0; i < _items.length; i++)
                          Flexible(
                            flex: selectedIndex == i ? 2 : 1,
                            child: _GlassNavItem(
                              icon: _items[i].icon,
                              selectedIcon: _items[i].selectedIcon,
                              label: _items[i].label,
                              selected: selectedIndex == i,
                              isCompact: isCompact,
                              showBadge: i == 3 && leaveBadgeCount > 0,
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
    );
  }
}

class _GlassNavItem extends StatelessWidget {
  const _GlassNavItem({
    required this.icon,
    required this.selectedIcon,
    required this.label,
    required this.selected,
    required this.isCompact,
    required this.showBadge,
    required this.onTap,
  });

  final IconData icon;
  final IconData selectedIcon;
  final String label;
  final bool selected;
  final bool isCompact;
  final bool showBadge;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;

    return Tooltip(
      message: label,
      child: Semantics(
        selected: selected,
        button: true,
        label: label,
        child: Material(
          color: Colors.transparent,
          child: InkWell(
            onTap: onTap,
            borderRadius: BorderRadius.circular(999),
            splashColor: colors.primary.withValues(alpha: 0.14),
            highlightColor: colors.primary.withValues(alpha: 0.08),
            child: AnimatedContainer(
              duration: const Duration(milliseconds: 280),
              curve: Curves.easeOutBack,
              padding: EdgeInsets.symmetric(
                horizontal: selected ? (isCompact ? 12 : 16) : 12,
                vertical: 10,
              ),
              decoration: BoxDecoration(
                color: selected
                    ? colors.primaryContainer.withValues(alpha: 0.92)
                    : Colors.transparent,
                borderRadius: BorderRadius.circular(999),
                border: selected
                    ? Border.all(
                        color: colors.primary.withValues(alpha: 0.18),
                        width: 1,
                      )
                    : null,
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  AnimatedScale(
                    scale: selected ? 1.08 : 1.0,
                    duration: const Duration(milliseconds: 240),
                    curve: Curves.easeOutBack,
                    child: Badge(
                      isLabelVisible: showBadge,
                      smallSize: 8,
                      child: Icon(
                        selected ? selectedIcon : icon,
                        size: 22,
                        color: selected
                            ? colors.onPrimaryContainer
                            : colors.onSurfaceVariant,
                      ),
                    ),
                  ),
                  Flexible(
                    child: AnimatedSize(
                      duration: const Duration(milliseconds: 260),
                      curve: Curves.easeOutCubic,
                      alignment: Alignment.centerLeft,
                      child: selected
                          ? Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                const SizedBox(width: 7),
                                Flexible(
                                  child: AnimatedOpacity(
                                    opacity: selected ? 1 : 0,
                                    duration: const Duration(milliseconds: 200),
                                    child: Text(
                                      label,
                                      maxLines: 1,
                                      softWrap: false,
                                      overflow: TextOverflow.ellipsis,
                                      style: theme.textTheme.labelMedium?.copyWith(
                                        fontWeight: FontWeight.w700,
                                        color: colors.onPrimaryContainer,
                                      ),
                                    ),
                                  ),
                                ),
                              ],
                            )
                          : const SizedBox.shrink(),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
