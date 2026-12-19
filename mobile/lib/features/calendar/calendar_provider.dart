import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';

class CalendarHoliday {
  const CalendarHoliday({
    required this.id,
    required this.holidayDate,
    required this.description,
  });

  final String id;
  final String holidayDate;
  final String description;

  factory CalendarHoliday.fromJson(Map<String, dynamic> json) {
    return CalendarHoliday(
      id: json['id'] as String,
      holidayDate: json['holiday_date'] as String,
      description: json['description'] as String? ?? '',
    );
  }
}

class CalendarAttendanceRecord {
  const CalendarAttendanceRecord({
    required this.attendanceDate,
    required this.status,
    required this.lateMinutes,
    this.checkInAt,
    this.checkOutAt,
  });

  final String attendanceDate;
  final String status;
  final int lateMinutes;
  final String? checkInAt;
  final String? checkOutAt;

  factory CalendarAttendanceRecord.fromJson(Map<String, dynamic> json) {
    return CalendarAttendanceRecord(
      attendanceDate: json['attendance_date'] as String,
      status: json['status'] as String,
      lateMinutes: json['late_minutes'] as int? ?? 0,
      checkInAt: json['check_in_at'] as String?,
      checkOutAt: json['check_out_at'] as String?,
    );
  }
}

class CalendarSummary {
  const CalendarSummary({
    this.hadir = 0,
    this.terlambat = 0,
    this.izin = 0,
    this.sakit = 0,
    this.cuti = 0,
    this.alpha = 0,
  });

  final int hadir;
  final int terlambat;
  final int izin;
  final int sakit;
  final int cuti;
  final int alpha;

  factory CalendarSummary.fromJson(Map<String, dynamic> json) {
    return CalendarSummary(
      hadir: json['hadir'] as int? ?? 0,
      terlambat: json['terlambat'] as int? ?? 0,
      izin: json['izin'] as int? ?? 0,
      sakit: json['sakit'] as int? ?? 0,
      cuti: json['cuti'] as int? ?? 0,
      alpha: json['alpha'] as int? ?? 0,
    );
  }
}

class CalendarState {
  const CalendarState({
    required this.year,
    required this.month,
    required this.selectedDate,
    this.loading = false,
    this.error,
    this.workingDays = const [1, 2, 3, 4, 5],
    this.holidays = const {},
    this.records = const {},
    this.summary = const CalendarSummary(),
  });

  final int year;
  final int month;
  final String selectedDate;
  final bool loading;
  final String? error;
  final List<int> workingDays;
  final Map<String, CalendarHoliday> holidays;
  final Map<String, CalendarAttendanceRecord> records;
  final CalendarSummary summary;

  CalendarState copyWith({
    int? year,
    int? month,
    String? selectedDate,
    bool? loading,
    String? error,
    bool clearError = false,
    List<int>? workingDays,
    Map<String, CalendarHoliday>? holidays,
    Map<String, CalendarAttendanceRecord>? records,
    CalendarSummary? summary,
  }) {
    return CalendarState(
      year: year ?? this.year,
      month: month ?? this.month,
      selectedDate: selectedDate ?? this.selectedDate,
      loading: loading ?? this.loading,
      error: clearError ? null : (error ?? this.error),
      workingDays: workingDays ?? this.workingDays,
      holidays: holidays ?? this.holidays,
      records: records ?? this.records,
      summary: summary ?? this.summary,
    );
  }
}

String formatIsoDate(DateTime dt) {
  final m = dt.month.toString().padLeft(2, '0');
  final d = dt.day.toString().padLeft(2, '0');
  return '${dt.year}-$m-$d';
}

class CalendarNotifier extends Notifier<CalendarState> {
  @override
  CalendarState build() {
    final now = DateTime.now();
    Future.microtask(loadAll);
    return CalendarState(
      year: now.year,
      month: now.month,
      selectedDate: formatIsoDate(now),
      loading: true,
    );
  }

  Dio get _dio => ref.read(dioProvider);

  Future<void> loadAll() async {
    final reqMonth = state.month;
    final reqYear = state.year;
    state = state.copyWith(loading: true, clearError: true);
    try {
      final schoolFuture = _dio.get<Map<String, dynamic>>('/mobile/school');
      final holidaysFuture = _dio.get<List<dynamic>>('/mobile/holidays');
      final logsFuture = _dio.get<Map<String, dynamic>>(
        '/mobile/attendance/logs',
        queryParameters: {'month': reqMonth, 'year': reqYear},
      );

      await Future.wait([schoolFuture, holidaysFuture, logsFuture]);

      // Ignore stale response if the user already switched months.
      if (state.month != reqMonth || state.year != reqYear) return;

      final schoolResp = await schoolFuture;
      final holidaysResp = await holidaysFuture;
      final logsResp = await logsFuture;

      final schoolJson = schoolResp.data ?? const <String, dynamic>{};
      final rawDays = (schoolJson['working_days'] as List<dynamic>?)
              ?.map((e) => (e as num).toInt())
              .toList() ??
          const [1, 2, 3, 4, 5];

      final holidayList = holidaysResp.data ?? const <dynamic>[];
      final holidayMap = <String, CalendarHoliday>{};
      for (final item in holidayList) {
        final h = CalendarHoliday.fromJson(item as Map<String, dynamic>);
        holidayMap[h.holidayDate] = h;
      }

      final logsJson = logsResp.data ?? const <String, dynamic>{};
      final summary = CalendarSummary.fromJson(
        logsJson['summary'] as Map<String, dynamic>? ?? const {},
      );
      final recordMap = <String, CalendarAttendanceRecord>{};
      for (final item in (logsJson['records'] as List<dynamic>? ?? const [])) {
        final r = CalendarAttendanceRecord.fromJson(
          item as Map<String, dynamic>,
        );
        recordMap[r.attendanceDate] = r;
      }

      state = state.copyWith(
        loading: false,
        workingDays: rawDays.isEmpty ? const [1, 2, 3, 4, 5] : rawDays,
        holidays: holidayMap,
        records: recordMap,
        summary: summary,
      );
    } catch (e) {
      if (state.month != reqMonth || state.year != reqYear) return;
      state = state.copyWith(loading: false, error: extractApiError(e));
    }
  }

  Future<void> shiftMonth(int delta) async {
    final dt = DateTime(state.year, state.month + delta, 1);
    state = state.copyWith(
      year: dt.year,
      month: dt.month,
      selectedDate: formatIsoDate(dt),
    );
    await loadAll();
  }

  Future<void> goToday() async {
    final now = DateTime.now();
    state = state.copyWith(
      year: now.year,
      month: now.month,
      selectedDate: formatIsoDate(now),
    );
    await loadAll();
  }

  void selectDate(String isoDate) {
    state = state.copyWith(selectedDate: isoDate);
  }
}

final calendarProvider =
    NotifierProvider<CalendarNotifier, CalendarState>(CalendarNotifier.new);
