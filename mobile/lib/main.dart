import 'package:flutter_dotenv/flutter_dotenv.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import 'core/notifications/push_service.dart';
import 'core/theme/app_theme.dart';
import 'features/attendance/attendance_tab.dart';
import 'features/auth/auth_provider.dart';
import 'features/auth/login_screen.dart';
import 'features/leaves/leaves_provider.dart';
import 'features/leaves/leaves_tab.dart';
import 'features/logs/logs_tab.dart';
import 'features/notifications/notifications_provider.dart';
import 'features/notifications/notifications_screen.dart';
import 'features/updater/update_sheet.dart';
import 'features/updater/updater_service.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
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

class _TapGuruHomeShellState extends ConsumerState<TapGuruHomeShell> {
  int _tabIndex = 0;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _initPushAndUpdater();
    });
  }

  Future<void> _initPushAndUpdater() async {
    await ref.read(pushNotificationServiceProvider).initialize(
      onDeepLink: (data) {
        final type = data['notif_type'] as String?;
        if (type == 'LEAVE_REVIEW' && mounted) {
          final leaveId = data['leave_id'] as String?;
          ref.read(leavesProvider.notifier).highlightLeave(leaveId);
          setState(() => _tabIndex = 2);
        }
      },
    );
    await ref.read(pushNotificationServiceProvider).syncDeviceToken();

    final updateInfo = await ref.read(updaterServiceProvider).checkForUpdate();
    if (updateInfo != null && mounted) {
      await showModalBottomSheet<void>(
        context: context,
        isDismissible: !updateInfo.forceUpdate,
        enableDrag: !updateInfo.forceUpdate,
        builder: (_) => UpdateBottomSheet(info: updateInfo),
      );
    }
  }

  void _openInbox() {
    Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => NotificationsScreen(
          onOpenLeaveDeepLink: (leaveId) {
            ref.read(leavesProvider.notifier).highlightLeave(leaveId);
            if (mounted) setState(() => _tabIndex = 2);
          },
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final auth = ref.watch(authProvider);
    final unreadCount = ref.watch(notificationsProvider).unreadCount;

    return Scaffold(
      appBar: AppBar(
        title: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const Text('TapGuru'),
            if (auth.user != null)
              Text(
                auth.user!.fullName,
                style: Theme.of(context).textTheme.labelSmall,
              ),
          ],
        ),
        actions: [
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
            onPressed: () => ref.read(authProvider.notifier).signOut(),
            icon: const Icon(Icons.logout_rounded),
          ),
        ],
      ),
      body: IndexedStack(
        index: _tabIndex,
        children: const [
          AttendanceTab(),
          LogsTab(),
          LeavesTab(),
        ],
      ),
      bottomNavigationBar: M3ENavigationBar(
        selectedIndex: _tabIndex,
        onDestinationSelected: (idx) => setState(() => _tabIndex = idx),
        destinations: const [
          M3ENavigationBarDestination(
            icon: Icon(Icons.fingerprint_outlined),
            selectedIcon: Icon(Icons.fingerprint_rounded),
            label: 'Absensi',
          ),
          M3ENavigationBarDestination(
            icon: Icon(Icons.history_outlined),
            selectedIcon: Icon(Icons.history_rounded),
            label: 'Riwayat',
          ),
          M3ENavigationBarDestination(
            icon: Icon(Icons.event_note_outlined),
            selectedIcon: Icon(Icons.event_note_rounded),
            label: 'Cuti / Izin',
          ),
        ],
      ),
    );
  }
}
