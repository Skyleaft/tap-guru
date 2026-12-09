import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../core/network/dio_client.dart';

class LeaveItem {
  const LeaveItem({
    required this.id,
    required this.leaveType,
    required this.startDate,
    required this.endDate,
    required this.reason,
    required this.status,
    this.reviewNote,
    this.attachmentUrl,
  });

  final String id;
  final String leaveType;
  final String startDate;
  final String endDate;
  final String reason;
  final String status;
  final String? reviewNote;
  final String? attachmentUrl;

  factory LeaveItem.fromJson(Map<String, dynamic> json) {
    return LeaveItem(
      id: json['id'] as String,
      leaveType: json['leave_type'] as String,
      startDate: json['start_date'] as String,
      endDate: json['end_date'] as String,
      reason: json['reason'] as String,
      status: json['status'] as String,
      reviewNote: json['review_note'] as String?,
      attachmentUrl: json['attachment_url'] as String?,
    );
  }
}

class LeavesState {
  const LeavesState({
    this.loading = false,
    this.submitting = false,
    this.items = const [],
    this.highlightedLeaveId,
    this.error,
  });

  final bool loading;
  final bool submitting;
  final List<LeaveItem> items;
  final String? highlightedLeaveId;
  final String? error;

  LeavesState copyWith({
    bool? loading,
    bool? submitting,
    List<LeaveItem>? items,
    String? highlightedLeaveId,
    String? error,
  }) {
    return LeavesState(
      loading: loading ?? this.loading,
      submitting: submitting ?? this.submitting,
      items: items ?? this.items,
      highlightedLeaveId: highlightedLeaveId ?? this.highlightedLeaveId,
      error: error,
    );
  }
}

class LeavesNotifier extends Notifier<LeavesState> {
  @override
  LeavesState build() {
    Future.microtask(loadLeaves);
    return const LeavesState(loading: true);
  }

  Dio get _dio => ref.read(dioProvider);

  void highlightLeave(String? leaveId) {
    state = state.copyWith(highlightedLeaveId: leaveId);
  }

  Future<void> loadLeaves() async {
    state = state.copyWith(loading: true, error: null);
    try {
      final resp = await _dio.get<List<dynamic>>('/mobile/leaves');
      final list = (resp.data ?? [])
          .map((e) => LeaveItem.fromJson(e as Map<String, dynamic>))
          .toList();
      state = state.copyWith(loading: false, items: list);
    } catch (e) {
      state = state.copyWith(loading: false, error: extractApiError(e));
    }
  }

  Future<bool> submitLeave({
    required String leaveType,
    required String startDate,
    required String endDate,
    required String reason,
    String? attachmentPath,
  }) async {
    state = state.copyWith(submitting: true, error: null);
    try {
      final formMap = <String, dynamic>{
        'leave_type': leaveType,
        'start_date': startDate,
        'end_date': endDate,
        'reason': reason,
      };
      if (attachmentPath != null && attachmentPath.isNotEmpty) {
        formMap['attachment'] = await MultipartFile.fromFile(attachmentPath);
      }
      await _dio.post<Map<String, dynamic>>(
        '/mobile/leaves',
        data: FormData.fromMap(formMap),
      );
      state = state.copyWith(submitting: false);
      await loadLeaves();
      return true;
    } catch (e) {
      state = state.copyWith(submitting: false, error: extractApiError(e));
      return false;
    }
  }
}

final leavesProvider = NotifierProvider<LeavesNotifier, LeavesState>(
  LeavesNotifier.new,
);
