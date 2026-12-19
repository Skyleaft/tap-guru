import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/network/dio_client.dart';
import '../../core/ui/responsive.dart';

class MonthlyLogsData {
  const MonthlyLogsData({
    required this.month,
    required this.year,
    required this.hadir,
    required this.terlambat,
    required this.izin,
    required this.sakit,
    required this.cuti,
    required this.alpha,
    required this.records,
  });

  final int month;
  final int year;
  final int hadir;
  final int terlambat;
  final int izin;
  final int sakit;
  final int cuti;
  final int alpha;
  final List<Map<String, dynamic>> records;
}

class LogsTab extends ConsumerStatefulWidget {
  const LogsTab({super.key});

  @override
  ConsumerState<LogsTab> createState() => _LogsTabState();
}

class _LogsTabState extends ConsumerState<LogsTab> {
  late int _month;
  late int _year;
  bool _loading = false;
  String? _error;
  MonthlyLogsData? _data;

  @override
  void initState() {
    super.initState();
    final now = DateTime.now();
    _month = now.month;
    _year = now.year;
    _fetchLogs();
  }

  Future<void> _fetchLogs() async {
    setState(() {
      _loading = true;
      _error = null;
    });
    try {
      final resp = await ref.read(dioProvider).get<Map<String, dynamic>>(
        '/mobile/attendance/logs',
        queryParameters: {'month': _month, 'year': _year},
      );
      final data = resp.data!;
      final summary = data['summary'] as Map<String, dynamic>;
      final list = (data['records'] as List<dynamic>)
          .map((e) => e as Map<String, dynamic>)
          .toList();

      if (mounted) {
        setState(() {
          _data = MonthlyLogsData(
            month: data['month'] as int,
            year: data['year'] as int,
            hadir: summary['hadir'] as int? ?? 0,
            terlambat: summary['terlambat'] as int? ?? 0,
            izin: summary['izin'] as int? ?? 0,
            sakit: summary['sakit'] as int? ?? 0,
            cuti: summary['cuti'] as int? ?? 0,
            alpha: summary['alpha'] as int? ?? 0,
            records: list,
          );
        });
      }
    } catch (e) {
      if (mounted) {
        setState(() => _error = extractApiError(e));
      }
    } finally {
      if (mounted) setState(() => _loading = false);
    }
  }

  void _shiftMonth(int delta) {
    final dt = DateTime(_year, _month + delta, 1);
    setState(() {
      _month = dt.month;
      _year = dt.year;
    });
    _fetchLogs();
  }

  String _formatClock(String? iso) {
    if (iso == null) return '-';
    final dt = DateTime.tryParse(iso)?.toLocal();
    if (dt == null) return iso;
    return '${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  }

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;

    return RefreshIndicator(
      onRefresh: _fetchLogs,
      child: ListView(
        padding: ResponsiveLayout.listPadding(context),
        children: [
          M3ECard(
            variant: M3ECardVariant.filled,
            padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
            child: Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              children: [
                IconButton(
                  onPressed: () => _shiftMonth(-1),
                  icon: const Icon(Icons.chevron_left_rounded),
                ),
                Expanded(
                  child: Text(
                    'Periode ${_month.toString().padLeft(2, '0')} / $_year',
                    textAlign: TextAlign.center,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: Theme.of(context).textTheme.titleMedium?.copyWith(
                          fontWeight: FontWeight.w700,
                        ),
                  ),
                ),
                IconButton(
                  onPressed: () => _shiftMonth(1),
                  icon: const Icon(Icons.chevron_right_rounded),
                ),
              ],
            ),
          ),
          const SizedBox(height: 12),
          if (_data != null)
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                Chip(label: Text('Hadir: ${_data!.hadir}')),
                Chip(label: Text('Terlambat: ${_data!.terlambat}')),
                Chip(label: Text('Izin: ${_data!.izin}')),
                Chip(label: Text('Sakit: ${_data!.sakit}')),
                Chip(label: Text('Cuti: ${_data!.cuti}')),
                Chip(label: Text('Alpha: ${_data!.alpha}')),
              ],
            ),
          const SizedBox(height: 14),
          if (_loading)
            const Center(child: Padding(padding: EdgeInsets.all(24), child: CircularProgressIndicator()))
          else if (_error != null)
            Container(
              padding: const EdgeInsets.all(14),
              decoration: BoxDecoration(
                color: colors.errorContainer,
                borderRadius: BorderRadius.circular(14),
              ),
              child: Text(_error!, style: TextStyle(color: colors.onErrorContainer)),
            )
          else if (_data == null || _data!.records.isEmpty)
            const Padding(
              padding: EdgeInsets.all(32),
              child: Center(child: Text('Belum ada catatan absensi pada bulan ini.')),
            )
          else
            ..._data!.records.map((r) {
              final status = r['status'] as String;
              final lateM = r['late_minutes'] as int? ?? 0;
              return Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: M3ECard(
                  variant: M3ECardVariant.outlined,
                  padding: const EdgeInsets.all(14),
                  child: SizedBox(
                    width: double.infinity,
                    child: Wrap(
                      alignment: WrapAlignment.spaceBetween,
                      crossAxisAlignment: WrapCrossAlignment.center,
                      spacing: 8,
                      runSpacing: 8,
                      children: [
                        Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              r['attendance_date'] as String,
                              style: Theme.of(context).textTheme.titleSmall?.copyWith(
                                    fontWeight: FontWeight.w700,
                                  ),
                            ),
                            const SizedBox(height: 4),
                            Text(
                              'Masuk ${_formatClock(r['check_in_at'] as String?)} • Pulang ${_formatClock(r['check_out_at'] as String?)}',
                              style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                    color: colors.onSurfaceVariant,
                                  ),
                            ),
                          ],
                        ),
                        Chip(
                          label: Text(lateM > 0 ? '$status (+${lateM}m)' : status),
                        ),
                      ],
                    ),
                  ),
                ),
              );
            }),
        ],
      ),
    );
  }
}
