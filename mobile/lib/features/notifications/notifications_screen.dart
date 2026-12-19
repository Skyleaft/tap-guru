import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ui/responsive.dart';
import 'notifications_provider.dart';

class NotificationsScreen extends ConsumerWidget {
  const NotificationsScreen({
    super.key,
    required this.onOpenLeaveDeepLink,
  });

  final void Function(String? leaveId) onOpenLeaveDeepLink;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final state = ref.watch(notificationsProvider);
    final colors = Theme.of(context).colorScheme;
    final showCompactAction = MediaQuery.sizeOf(context).width < 440;

    return Scaffold(
      appBar: AppBar(
        title: const Text(
          'Kotak Masuk Notifikasi',
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
        ),
        actions: [
          if (state.unreadCount > 0)
            showCompactAction
                ? IconButton(
                    tooltip: 'Tandai Semua Dibaca',
                    onPressed: () =>
                        ref.read(notificationsProvider.notifier).markAllRead(),
                    icon: const Icon(Icons.done_all_rounded),
                  )
                : TextButton(
                    onPressed: () =>
                        ref.read(notificationsProvider.notifier).markAllRead(),
                    child: const Text('Tandai Semua Dibaca'),
                  ),
        ],
      ),
      body: RefreshIndicator(
        onRefresh: () => ref.read(notificationsProvider.notifier).load(),
        child: state.items.isEmpty
            ? ListView(
                children: const [
                  SizedBox(height: 120),
                  Center(child: Text('Belum ada notifikasi.')),
                ],
              )
            : ListView.separated(
                padding: ResponsiveLayout.listPadding(context, bottomExtra: 16),
                itemCount: state.items.length,
                separatorBuilder: (_, _) => const SizedBox(height: 10),
                itemBuilder: (context, idx) {
                  final item = state.items[idx];
                  return M3ECard(
                    variant: item.isRead
                        ? M3ECardVariant.outlined
                        : M3ECardVariant.filled,
                    padding: const EdgeInsets.all(14),
                    onPressed: () async {
                      if (!item.isRead) {
                        await ref.read(notificationsProvider.notifier).markRead(item.id);
                      }
                      if (item.notifType == 'LEAVE_REVIEW') {
                        final leaveId = item.data['leave_id'] as String?;
                        if (context.mounted) Navigator.of(context).pop();
                        onOpenLeaveDeepLink(leaveId);
                      }
                    },
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Icon(
                          item.notifType == 'LEAVE_REVIEW'
                              ? Icons.event_available_rounded
                              : Icons.campaign_rounded,
                          color: item.isRead ? colors.onSurfaceVariant : colors.primary,
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Text(
                                item.title,
                                style: Theme.of(context).textTheme.titleSmall?.copyWith(
                                      fontWeight: item.isRead
                                          ? FontWeight.w500
                                          : FontWeight.w700,
                                    ),
                              ),
                              const SizedBox(height: 4),
                              Text(item.body),
                            ],
                          ),
                        ),
                        if (!item.isRead)
                          Container(
                            width: 10,
                            height: 10,
                            margin: const EdgeInsets.only(top: 4),
                            decoration: BoxDecoration(
                              color: colors.primary,
                              shape: BoxShape.circle,
                            ),
                          ),
                      ],
                    ),
                  );
                },
              ),
      ),
    );
  }
}
