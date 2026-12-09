import 'dart:convert';
import 'dart:io';

import 'package:dio/dio.dart';
import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_local_notifications/flutter_local_notifications.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../network/dio_client.dart';

typedef DeepLinkCallback = void Function(Map<String, dynamic> data);

class PushNotificationService {
  PushNotificationService(this._dio);

  final Dio _dio;
  final FlutterLocalNotificationsPlugin _localNotifications =
      FlutterLocalNotificationsPlugin();
  bool _initialized = false;

  Future<void> initialize({required DeepLinkCallback onDeepLink}) async {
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

    const channel = AndroidNotificationChannel(
      'tapguru_alerts',
      'Notifikasi TapGuru',
      description: 'Persetujuan cuti/izin dan pengumuman sekolah',
      importance: Importance.high,
    );
    await _localNotifications
        .resolvePlatformSpecificImplementation<
            AndroidFlutterLocalNotificationsPlugin>()
        ?.createNotificationChannel(channel);

    try {
      await Firebase.initializeApp();
      final messaging = FirebaseMessaging.instance;
      await messaging.requestPermission(alert: true, badge: true, sound: true);

      messaging.onRegistered.listen((token) {
        if (token.isNotEmpty) {
          _registerToken(token);
        }
      });

      await messaging.register();

      FirebaseMessaging.onMessage.listen((message) async {
        final notif = message.notification;
        if (notif != null) {
          await _localNotifications.show(
            id: notif.hashCode,
            title: notif.title,
            body: notif.body,
            notificationDetails: const NotificationDetails(
              android: AndroidNotificationDetails(
                'tapguru_alerts',
                'Notifikasi TapGuru',
                importance: Importance.high,
                priority: Priority.high,
              ),
              iOS: DarwinNotificationDetails(),
            ),
            payload: jsonEncode(message.data),
          );
        }
      });

      FirebaseMessaging.onMessageOpenedApp.listen((message) {
        onDeepLink(message.data);
      });

      final initialMsg = await messaging.getInitialMessage();
      if (initialMsg != null) {
        onDeepLink(initialMsg.data);
      }
    } catch (e) {
      // Gracefully ignore when Firebase google-services.json is not yet configured in local dev
      debugPrint('FCM initialization skipped: $e');
    }
  }

  Future<void> syncDeviceToken() async {
    try {
      if (Firebase.apps.isEmpty) return;
      await FirebaseMessaging.instance.register();
    } catch (_) {}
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
    } catch (e) {
      debugPrint('FCM token registration deferred: $e');
    }
  }
}

final pushNotificationServiceProvider = Provider<PushNotificationService>((ref) {
  return PushNotificationService(ref.read(dioProvider));
});
