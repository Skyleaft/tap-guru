import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/location/location_service.dart';
import '../../core/network/dio_client.dart';

class SchoolProfileInfo {
  const SchoolProfileInfo({
    required this.schoolName,
    this.npsn,
    required this.address,
    required this.city,
    required this.province,
    required this.timezone,
  });

  final String schoolName;
  final String? npsn;
  final String address;
  final String city;
  final String province;
  final String timezone;

  factory SchoolProfileInfo.fromJson(Map<String, dynamic> json) {
    return SchoolProfileInfo(
      schoolName: json['school_name'] as String,
      npsn: json['npsn'] as String?,
      address: json['address'] as String? ?? '',
      city: json['city'] as String? ?? '',
      province: json['province'] as String? ?? '',
      timezone: json['timezone'] as String? ?? 'Asia/Jakarta',
    );
  }
}

class TodayAttendanceRecord {
  const TodayAttendanceRecord({
    required this.id,
    required this.attendanceDate,
    required this.status,
    required this.lateMinutes,
    required this.geofenceBypassed,
    this.checkInAt,
    this.checkOutAt,
    this.checkInDistanceM,
    this.checkOutDistanceM,
  });

  final String id;
  final String attendanceDate;
  final String status;
  final int lateMinutes;
  final bool geofenceBypassed;
  final String? checkInAt;
  final String? checkOutAt;
  final double? checkInDistanceM;
  final double? checkOutDistanceM;

  factory TodayAttendanceRecord.fromJson(Map<String, dynamic> json) {
    return TodayAttendanceRecord(
      id: json['id'] as String,
      attendanceDate: json['attendance_date'] as String,
      status: json['status'] as String,
      lateMinutes: json['late_minutes'] as int? ?? 0,
      geofenceBypassed: json['geofence_bypassed'] as bool? ?? false,
      checkInAt: json['check_in_at'] as String?,
      checkOutAt: json['check_out_at'] as String?,
      checkInDistanceM: (json['check_in_distance_m'] as num?)?.toDouble(),
      checkOutDistanceM: (json['check_out_distance_m'] as num?)?.toDouble(),
    );
  }
}

class TodayAttendanceState {
  const TodayAttendanceState({
    this.loading = false,
    this.submitting = false,
    this.todayDate = '-',
    this.geofenceEnabled = true,
    this.schoolLat = 0,
    this.schoolLng = 0,
    this.radiusMeters = 100,
    this.checkInStart = '06:00:00',
    this.checkInDeadline = '07:15:00',
    this.checkOutStart = '14:00:00',
    this.timezone = 'Asia/Jakarta',
    this.attendance,
    this.school,
    this.currentDistanceM,
    this.gpsAccuracyM,
    this.isMocked = false,
    this.message,
    this.error,
  });

  final bool loading;
  final bool submitting;
  final String todayDate;
  final bool geofenceEnabled;
  final double schoolLat;
  final double schoolLng;
  final int radiusMeters;
  final String checkInStart;
  final String checkInDeadline;
  final String checkOutStart;
  final String timezone;
  final TodayAttendanceRecord? attendance;
  final SchoolProfileInfo? school;
  final double? currentDistanceM;
  final double? gpsAccuracyM;
  final bool isMocked;
  final String? message;
  final String? error;

  TodayAttendanceState copyWith({
    bool? loading,
    bool? submitting,
    String? todayDate,
    bool? geofenceEnabled,
    double? schoolLat,
    double? schoolLng,
    int? radiusMeters,
    String? checkInStart,
    String? checkInDeadline,
    String? checkOutStart,
    String? timezone,
    TodayAttendanceRecord? attendance,
    bool clearAttendance = false,
    SchoolProfileInfo? school,
    double? currentDistanceM,
    double? gpsAccuracyM,
    bool? isMocked,
    String? message,
    String? error,
  }) {
    return TodayAttendanceState(
      loading: loading ?? this.loading,
      submitting: submitting ?? this.submitting,
      todayDate: todayDate ?? this.todayDate,
      geofenceEnabled: geofenceEnabled ?? this.geofenceEnabled,
      schoolLat: schoolLat ?? this.schoolLat,
      schoolLng: schoolLng ?? this.schoolLng,
      radiusMeters: radiusMeters ?? this.radiusMeters,
      checkInStart: checkInStart ?? this.checkInStart,
      checkInDeadline: checkInDeadline ?? this.checkInDeadline,
      checkOutStart: checkOutStart ?? this.checkOutStart,
      timezone: timezone ?? this.timezone,
      attendance: clearAttendance ? null : (attendance ?? this.attendance),
      school: school ?? this.school,
      currentDistanceM: currentDistanceM ?? this.currentDistanceM,
      gpsAccuracyM: gpsAccuracyM ?? this.gpsAccuracyM,
      isMocked: isMocked ?? this.isMocked,
      message: message,
      error: error,
    );
  }
}

class AttendanceNotifier extends Notifier<TodayAttendanceState> {
  @override
  TodayAttendanceState build() {
    Future.microtask(loadToday);
    return const TodayAttendanceState(loading: true);
  }

  Dio get _dio => ref.read(dioProvider);
  LocationService get _location => ref.read(locationServiceProvider);

  Future<void> loadToday() async {
    state = state.copyWith(loading: true, error: null, message: null);
    try {
      final results = await Future.wait([
        _dio.get<Map<String, dynamic>>('/mobile/attendance/today'),
        _dio.get<Map<String, dynamic>>('/mobile/school'),
      ]);

      final data = results[0].data!;
      final schoolData = results[1].data!;
      final attJson = data['attendance'] as Map<String, dynamic>?;

      state = state.copyWith(
        loading: false,
        todayDate: data['today_date'] as String,
        geofenceEnabled: data['geofence_enabled'] as bool? ?? true,
        schoolLat: (data['school_lat'] as num).toDouble(),
        schoolLng: (data['school_lng'] as num).toDouble(),
        radiusMeters: data['radius_meters'] as int? ?? 100,
        checkInStart: data['check_in_start'] as String? ?? '06:00:00',
        checkInDeadline: data['check_in_deadline'] as String? ?? '07:15:00',
        checkOutStart: data['check_out_start'] as String? ?? '14:00:00',
        timezone: data['timezone'] as String? ?? 'Asia/Jakarta',
        attendance: attJson == null ? null : TodayAttendanceRecord.fromJson(attJson),
        clearAttendance: attJson == null,
        school: SchoolProfileInfo.fromJson(schoolData),
      );

      await refreshDistance(promptPermission: false);
    } catch (e) {
      state = state.copyWith(loading: false, error: extractApiError(e));
    }
  }

  Future<void> refreshDistance({bool promptPermission = true}) async {
    try {
      final pos = await _location.getCurrentPosition(
        promptPermission: promptPermission,
      );
      final d = _location.distanceMeters(
        pos.latitude,
        pos.longitude,
        state.schoolLat,
        state.schoolLng,
      );
      state = state.copyWith(
        currentDistanceM: d,
        gpsAccuracyM: pos.accuracyMeters,
        isMocked: pos.isMocked,
      );
    } catch (_) {}
  }

  Future<void> checkIn() async {
    await _submitAttendance('/mobile/attendance/check-in', 'Check-in berhasil dicatat.');
  }

  Future<void> checkOut() async {
    await _submitAttendance('/mobile/attendance/check-out', 'Check-out berhasil dicatat.');
  }

  Future<void> _submitAttendance(String endpoint, String successMsg) async {
    state = state.copyWith(submitting: true, error: null, message: null);
    try {
      final pos = await _location.getCurrentPosition();
      final d = _location.distanceMeters(
        pos.latitude,
        pos.longitude,
        state.schoolLat,
        state.schoolLng,
      );

      final resp = await _dio.post<Map<String, dynamic>>(
        endpoint,
        data: {
          'latitude': pos.latitude,
          'longitude': pos.longitude,
          'accuracy_meters': pos.accuracyMeters,
          'is_mock_location': pos.isMocked,
        },
      );

      final record = TodayAttendanceRecord.fromJson(resp.data!);
      state = state.copyWith(
        submitting: false,
        attendance: record,
        currentDistanceM: d,
        gpsAccuracyM: pos.accuracyMeters,
        isMocked: pos.isMocked,
        message: successMsg,
      );
    } catch (e) {
      state = state.copyWith(submitting: false, error: extractApiError(e));
    }
  }
}

final attendanceProvider =
    NotifierProvider<AttendanceNotifier, TodayAttendanceState>(
  AttendanceNotifier.new,
);
