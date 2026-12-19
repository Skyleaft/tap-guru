import 'dart:convert';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../firebase_options.dart';
import '../network/dio_client.dart';

typedef DeepLinkCallback = void Function(Map<String, dynamic> data);

const String kTapGuruNotificationChannelId = 'tapguru_alerts';
const String kTapGuruNotificationChannelName = 'Notifikasi TapGuru';
const String kTapGuruNotificationChannelDesc =
    'Persetujuan cuti/izin dan pengumuman sekolah';

@pragma('vm:entry-point')
Future<void> firebaseMessagingBackgroundHandler(RemoteMessage message) async {
  try {
    if (Firebase.apps.isEmpty) {
      await Firebase.initializeApp(
        options: DefaultFirebaseOptions.currentPlatform,
      );
    }
  } catch (e) {
    debugPrint('FCM background init failed: $e');
  }

  // If the backend/sender sends a data-only message (no `notification` block),
  // Android won't auto-display it in background; show it via local notifications.
  if (message.notification == null) {
    final title = message.data['title']?.toString();
    final body = message.data['body']?.toString();
    if ((title != null && title.isNotEmpty) ||
        (body != null && body.isNotEmpty)) {
      final plugin = FlutterLocalNotificationsPlugin();
      const initSettings = InitializationSettings(
        android: AndroidInitializationSettings('@mipmap/ic_launcher'),
        iOS: DarwinInitializationSettings(),
      );
      await plugin.initialize(settings: initSettings);
      await _ensureAndroidChannel(plugin);
      await _showLocalNotification(
        plugin: plugin,
        id: _notificationIdFor(message),
        title: title,
        body: body,
        data: message.data,
      );
    }
  }
}

int _notificationIdFor(RemoteMessage message) {
  final raw = message.messageId?.hashCode ?? DateTime.now().millisecondsSinceEpoch;
  return raw & 0x7fffffff;
}

Future<void> _ensureAndroidChannel(
  FlutterLocalNotificationsPlugin plugin,
) async {
  const channel = AndroidNotificationChannel(
    kTapGuruNotificationChannelId,
    kTapGuruNotificationChannelName,
    description: kTapGuruNotificationChannelDesc,
    importance: Importance.max,
    playSound: true,
    enableVibration: true,
  );
  await plugin
      .resolvePlatformSpecificImplementation<
          AndroidFlutterLocalNotificationsPlugin>()
      ?.createNotificationChannel(channel);
}

Future<void> _showLocalNotification({
  required FlutterLocalNotificationsPlugin plugin,
  required int id,
  required String? title,
  required String? body,
  required Map<String, dynamic> data,
}) async {
  await plugin.show(
    id: id,
    title: title,
    body: body,
    notificationDetails: const NotificationDetails(
      android: AndroidNotificationDetails(
        kTapGuruNotificationChannelId,
        kTapGuruNotificationChannelName,
        channelDescription: kTapGuruNotificationChannelDesc,
        importance: Importance.high,
        priority: Priority.high,
      ),
      iOS: DarwinNotificationDetails(
        presentAlert: true,
        presentBadge: true,
        presentSound: true,
      ),
    ),
    payload: jsonEncode(data),
  );
}

class PushNotificationService {
  PushNotificationService(this._dio);

  final Dio _dio;
  final FlutterLocalNotificationsPlugin _localNotifications =
      FlutterLocalNotificationsPlugin();
  bool _initialized = false;
  String? _lastToken;

  Future<void> initialize({
    required DeepLinkCallback onDeepLink,
    VoidCallback? onMessageReceived,
    bool promptPermission = true,
  }) async {
    if (_initialized) return;
    _initialized = true;

    const androidInit = AndroidInitializationSettings('@mipmap/ic_launcher');
    const darwinInit = DarwinInitializationSettings();
    const initSettings = InitializationSettings(
      android: androidInit,
      iOS: darwinInit,
    );

    await _localNotifications.initialize(
      settings: initSettings,
      onDidReceiveNotificationResponse: (response) {
        if (response.payload != null && response.payload!.isNotEmpty) {
          try {
            final parsed = jsonDecode(response.payload!) as Map<String, dynamic>;
            onDeepLink(parsed);
          } catch (_) {}
        }
      },
    );

    if (promptPermission) {
      final androidPlugin = _localNotifications
          .resolvePlatformSpecificImplementation<
              AndroidFlutterLocalNotificationsPlugin>();
      await androidPlugin?.requestNotificationsPermission();
    }
    await _ensureAndroidChannel(_localNotifications);

    try {
      if (Firebase.apps.isEmpty) {
        await Firebase.initializeApp(
          options: DefaultFirebaseOptions.currentPlatform,
        );
      }
      final messaging = FirebaseMessaging.instance;
      if (promptPermission) {
        await messaging.requestPermission(alert: true, badge: true, sound: true);
      }
      await messaging.setForegroundNotificationPresentationOptions(
        alert: true,
        badge: true,
        sound: true,
      );

      // Attach message listeners BEFORE token registration so a token error
      // never blocks realtime foreground or deep-link notifications.
      FirebaseMessaging.onMessage.listen((message) async {
        onMessageReceived?.call();
        final notif = message.notification;
        final title = notif?.title ?? message.data['title']?.toString();
        final body = notif?.body ?? message.data['body']?.toString();
        debugPrint('FCM foreground message received: title=$title');

        if ((title != null && title.isNotEmpty) ||
            (body != null && body.isNotEmpty)) {
          await _showLocalNotification(
            plugin: _localNotifications,
            id: _notificationIdFor(message),
            title: title,
            body: body,
            data: message.data,
          );
        }
      });

      FirebaseMessaging.onMessageOpenedApp.listen((message) {
        onMessageReceived?.call();
        onDeepLink(message.data);
      });

      final initialMsg = await messaging.getInitialMessage();
      if (initialMsg != null) {
        onMessageReceived?.call();
        onDeepLink(initialMsg.data);
      }

      // Use classic FCM registration token (compatible with backend FCM v1
      // `message.token` payload) and avoid the disabled Android FID API.
      // ignore: deprecated_member_use
      messaging.onTokenRefresh.listen((token) {
        if (token.isNotEmpty) {
          _lastToken = token;
          _registerToken(token);
        }
      });

      await syncDeviceToken();
    } catch (e) {
      // Gracefully ignore when Firebase google-services.json is not yet configured in local dev
      debugPrint('FCM initialization skipped: $e');
    }
  }

  Future<bool> areNotificationsGranted() async {
    try {
      if (!kIsWeb && Platform.isAndroid) {
        final androidPlugin = _localNotifications
            .resolvePlatformSpecificImplementation<
                AndroidFlutterLocalNotificationsPlugin>();
        return (await androidPlugin?.areNotificationsEnabled()) ?? false;
      }
      if (Firebase.apps.isNotEmpty) {
        final settings =
            await FirebaseMessaging.instance.getNotificationSettings();
        return settings.authorizationStatus == AuthorizationStatus.authorized ||
            settings.authorizationStatus == AuthorizationStatus.provisional;
      }
    } catch (_) {}
    return false;
  }

  Future<bool> requestNotificationPermission() async {
    try {
      if (!kIsWeb && Platform.isAndroid) {
        final androidPlugin = _localNotifications
            .resolvePlatformSpecificImplementation<
                AndroidFlutterLocalNotificationsPlugin>();
        final granted = await androidPlugin?.requestNotificationsPermission();
        if (granted == true) return true;
        return (await androidPlugin?.areNotificationsEnabled()) ?? false;
      }
      if (Firebase.apps.isNotEmpty) {
        final settings = await FirebaseMessaging.instance.requestPermission(
          alert: true,
          badge: true,
          sound: true,
        );
        return settings.authorizationStatus == AuthorizationStatus.authorized ||
            settings.authorizationStatus == AuthorizationStatus.provisional;
      }
    } catch (e) {
      debugPrint('FCM requestNotificationPermission failed: $e');
    }
    return false;
  }

  Future<void> syncDeviceToken() async {
    try {
      if (Firebase.apps.isEmpty) return;
      final token = _lastToken ??
          // ignore: deprecated_member_use
          await FirebaseMessaging.instance.getToken();
      if (token != null && token.isNotEmpty) {
        _lastToken = token;
        await _registerToken(token);
      } else {
        debugPrint('FCM getToken returned null/empty');
      }
    } catch (e) {
      debugPrint('FCM syncDeviceToken failed: $e');
    }
  }

  Future<void> _registerToken(String token) async {
    try {
      final platform = (!kIsWeb && Platform.isIOS) ? 'IOS' : 'ANDROID';
      await _dio.post<void>(
        '/mobile/devices/token',
        data: {
          'fcm_token': token,
          'platform': platform,
          'device_name': kIsWeb ? 'Web' : Platform.operatingSystem,
        },
      );
      debugPrint('FCM token registered with backend');
    } catch (e) {
      debugPrint('FCM token registration deferred: $e');
    }
  }
}

final pushNotificationServiceProvider = Provider<PushNotificationService>((ref) {
  return PushNotificationService(ref.read(dioProvider));
});
