import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';

class AppNotificationItem {
  const AppNotificationItem({
    required this.id,
    required this.notifType,
    required this.title,
    required this.body,
    required this.data,
    required this.isRead,
    required this.createdAt,
  });

  final String id;
  final String notifType;
  final String title;
  final String body;
  final Map<String, dynamic> data;
  final bool isRead;
  final String createdAt;

  factory AppNotificationItem.fromJson(Map<String, dynamic> json) {
    return AppNotificationItem(
      id: json['id'] as String,
      notifType: json['notif_type'] as String,
      title: json['title'] as String,
      body: json['body'] as String,
      data: (json['data'] as Map<String, dynamic>?) ?? const {},
      isRead: json['is_read'] as bool? ?? false,
      createdAt: json['created_at'] as String,
    );
  }
}

class NotificationsState {
  const NotificationsState({
    this.loading = false,
    this.unreadCount = 0,
    this.items = const [],
    this.error,
  });

  final bool loading;
  final int unreadCount;
  final List<AppNotificationItem> items;
  final String? error;

  NotificationsState copyWith({
    bool? loading,
    int? unreadCount,
    List<AppNotificationItem>? items,
    String? error,
  }) {
    return NotificationsState(
      loading: loading ?? this.loading,
      unreadCount: unreadCount ?? this.unreadCount,
      items: items ?? this.items,
      error: error,
    );
  }
}

class NotificationsNotifier extends Notifier<NotificationsState> {
  @override
  NotificationsState build() {
    Future.microtask(load);
    return const NotificationsState(loading: true);
  }

  Dio get _dio => ref.read(dioProvider);

  Future<void> load() async {
    state = state.copyWith(loading: true, error: null);
    try {
      final resp = await _dio.get<Map<String, dynamic>>('/mobile/notifications');
      final data = resp.data!;
      final items = (data['items'] as List<dynamic>? ?? [])
          .map((e) => AppNotificationItem.fromJson(e as Map<String, dynamic>))
          .toList();
      state = state.copyWith(
        loading: false,
        unreadCount: data['unread_count'] as int? ?? 0,
        items: items,
      );
    } catch (e) {
      state = state.copyWith(loading: false, error: extractApiError(e));
    }
  }

  Future<void> markRead(String id) async {
    try {
      await _dio.patch<void>('/mobile/notifications/$id/read');
      await load();
    } catch (_) {}
  }

  Future<void> markAllRead() async {
    try {
      await _dio.patch<void>('/mobile/notifications/read-all');
      await load();
    } catch (_) {}
  }
}

final notificationsProvider =
    NotifierProvider<NotificationsNotifier, NotificationsState>(
  NotificationsNotifier.new,
);
