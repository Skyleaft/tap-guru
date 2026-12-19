import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ui/responsive.dart';
import 'calendar_provider.dart';

class CalendarTab extends ConsumerWidget {
  const CalendarTab({super.key});

  static const _monthNames = [
    'Januari',
    'Februari',
    'Maret',
    'April',
    'Mei',
    'Juni',
    'Juli',
    'Agustus',
    'September',
    'Oktober',
    'November',
    'Desember',
  ];

  static const _weekdayHeaders = ['Sen', 'Sel', 'Rab', 'Kam', 'Jum', 'Sab', 'Min'];
  static const _weekdayFull = [
    'Senin',
    'Selasa',
    'Rabu',
    'Kamis',
    'Jumat',
    'Sabtu',
    'Minggu',
  ];

  String _formatClock(String? iso) {
    if (iso == null) return '-';
    final dt = DateTime.tryParse(iso)?.toLocal();
    if (dt == null) return iso;
    return '${dt.hour.toString().padLeft(2, '0')}:${dt.minute.toString().padLeft(2, '0')}';
  }

  String _formatFullDate(String isoDate) {
    final dt = DateTime.tryParse(isoDate);
    if (dt == null) return isoDate;
    return '${_weekdayFull[dt.weekday - 1]}, ${dt.day} ${_monthNames[dt.month - 1]} ${dt.year}';
  }

  Color _statusColor(String status, ColorScheme colors) {
    switch (status) {
      case 'HADIR':
        return Colors.green.shade600;
      case 'TERLAMBAT':
        return Colors.amber.shade700;
      case 'IZIN':
      case 'SAKIT':
      case 'CUTI':
        return colors.tertiary;
      case 'ALPHA':
        return colors.error;
      default:
        return colors.outline;
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final state = ref.watch(calendarProvider);
    final notifier = ref.read(calendarProvider.notifier);
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final isCompact = ResponsiveLayout.isCompact(context);

    final todayIso = formatIsoDate(DateTime.now());
    final firstOfMonth = DateTime(state.year, state.month, 1);
    final leading = firstOfMonth.weekday - 1; // ISO Mon=1..Sun=7
    final daysInMonth = DateTime(state.year, state.month + 1, 0).day;
    final totalCells = ((leading + daysInMonth + 6) ~/ 7) * 7;
    final cells = List.generate(
      totalCells,
      (i) => DateTime(state.year, state.month, 1 - leading + i),
    );

    final monthPrefix =
        '${state.year}-${state.month.toString().padLeft(2, '0')}-';
    final monthHolidays = state.holidays.values
        .where((h) => h.holidayDate.startsWith(monthPrefix))
        .toList()
      ..sort((a, b) => a.holidayDate.compareTo(b.holidayDate));

    final selectedDt = DateTime.tryParse(state.selectedDate);
    final selectedIsWorkingDay =
        selectedDt != null && state.workingDays.contains(selectedDt.weekday);
    final selectedHoliday = state.holidays[state.selectedDate];
    final selectedRecord = state.records[state.selectedDate];

    return RefreshIndicator(
      onRefresh: notifier.loadAll,
      child: ListView(
        padding: ResponsiveLayout.listPadding(context),
        children: [
          M3ECard(
            variant: M3ECardVariant.elevated,
            padding: EdgeInsets.all(isCompact ? 12 : 16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                // Header: month title & navigation controls
                Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    Text(
                      '${_monthNames[state.month - 1]} ${state.year}',
                      style: theme.textTheme.titleLarge?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    Row(
                      mainAxisSize: MainAxisSize.min,
                      children: [
                        OutlinedButton.icon(
                          onPressed: notifier.goToday,
                          icon: const Icon(Icons.today_rounded, size: 18),
                          label: const Text('Hari Ini'),
                          style: OutlinedButton.styleFrom(
                            visualDensity: VisualDensity.compact,
                            padding: EdgeInsets.symmetric(
                              horizontal: isCompact ? 10 : 12,
                            ),
                          ),
                        ),
                        IconButton(
                          tooltip: 'Bulan sebelumnya',
                          onPressed: () => notifier.shiftMonth(-1),
                          icon: const Icon(Icons.chevron_left_rounded),
                        ),
                        IconButton(
                          tooltip: 'Bulan berikutnya',
                          onPressed: () => notifier.shiftMonth(1),
                          icon: const Icon(Icons.chevron_right_rounded),
                        ),
                      ],
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                // Legend synced with FE CalendarView
                Wrap(
                  spacing: 12,
                  runSpacing: 6,
                  children: [
                    _LegendDot(color: colors.primary, label: 'Hari Kerja'),
                    _LegendDot(color: colors.outline, label: 'Libur Rutin'),
                    _LegendDot(color: colors.error, label: 'Hari Libur'),
                    _LegendDot(color: Colors.green.shade600, label: 'Hadir'),
                    _LegendDot(color: Colors.amber.shade700, label: 'Terlambat'),
                    _LegendDot(color: colors.tertiary, label: 'Izin/Sakit/Cuti'),
                  ],
                ),
                const SizedBox(height: 14),
                if (state.loading)
                  const Padding(
                    padding: EdgeInsets.only(bottom: 10),
                    child: LinearProgressIndicator(),
                  ),
                // Weekday headers (Sen..Min)
                Row(
                  children: [
                    for (var i = 0; i < _weekdayHeaders.length; i++)
                      Expanded(
                        child: Padding(
                          padding: const EdgeInsets.symmetric(vertical: 6),
                          child: Text(
                            _weekdayHeaders[i],
                            textAlign: TextAlign.center,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: theme.textTheme.labelSmall?.copyWith(
                              fontWeight: FontWeight.w700,
                              color: state.workingDays.contains(i + 1)
                                  ? colors.onSurfaceVariant
                                  : colors.error.withValues(alpha: 0.85),
                            ),
                          ),
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: 4),
                // 7-column calendar grid
                GridView.builder(
                  shrinkWrap: true,
                  physics: const NeverScrollableScrollPhysics(),
                  gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                    crossAxisCount: 7,
                    crossAxisSpacing: isCompact ? 3 : 6,
                    mainAxisSpacing: isCompact ? 3 : 6,
                    childAspectRatio: isCompact ? 0.82 : 0.95,
                  ),
                  itemCount: cells.length,
                  itemBuilder: (context, index) {
                    final dt = cells[index];
                    final iso = formatIsoDate(dt);
                    final inMonth = dt.month == state.month;
                    final isWorkingDay = state.workingDays.contains(dt.weekday);
                    final holiday = state.holidays[iso];
                    final record = state.records[iso];
                    final isToday = iso == todayIso;
                    final isSelected = iso == state.selectedDate;

                    Color bg;
                    if (holiday != null) {
                      bg = colors.errorContainer.withValues(alpha: 0.55);
                    } else if (!isWorkingDay) {
                      bg = colors.surfaceContainerHighest.withValues(alpha: 0.65);
                    } else {
                      bg = colors.surfaceContainerLow;
                    }

                    Border? border;
                    if (isSelected) {
                      border = Border.all(color: colors.primary, width: 2.2);
                    } else if (isToday) {
                      border = Border.all(
                        color: colors.primary.withValues(alpha: 0.75),
                        width: 1.5,
                      );
                    } else if (holiday != null) {
                      border = Border.all(
                        color: colors.error.withValues(alpha: 0.45),
                      );
                    } else {
                      border = Border.all(
                        color: colors.outlineVariant.withValues(alpha: 0.45),
                      );
                    }

                    return Opacity(
                      opacity: inMonth ? 1.0 : 0.4,
                      child: InkWell(
                        borderRadius: BorderRadius.circular(10),
                        onTap: () => notifier.selectDate(iso),
                        child: Container(
                          decoration: BoxDecoration(
                            color: bg,
                            borderRadius: BorderRadius.circular(10),
                            border: border,
                          ),
                          padding: const EdgeInsets.symmetric(
                            horizontal: 2,
                            vertical: 4,
                          ),
                          child: Column(
                            mainAxisAlignment: MainAxisAlignment.center,
                            children: [
                              Text(
                                dt.day.toString(),
                                maxLines: 1,
                                style: theme.textTheme.labelMedium?.copyWith(
                                  fontWeight: isToday || isSelected
                                      ? FontWeight.w800
                                      : FontWeight.w600,
                                  color: holiday != null
                                      ? colors.onErrorContainer
                                      : isToday
                                          ? colors.primary
                                          : colors.onSurface,
                                ),
                              ),
                              const SizedBox(height: 3),
                              Row(
                                mainAxisAlignment: MainAxisAlignment.center,
                                children: [
                                  if (holiday != null)
                                    _StatusDot(color: colors.error),
                                  if (holiday != null && record != null)
                                    const SizedBox(width: 2),
                                  if (record != null)
                                    _StatusDot(
                                      color: _statusColor(record.status, colors),
                                    ),
                                  if (holiday == null &&
                                      record == null &&
                                      !isWorkingDay)
                                    Text(
                                      'Off',
                                      maxLines: 1,
                                      style: theme.textTheme.labelSmall?.copyWith(
                                        fontSize: 9,
                                        color: colors.onSurfaceVariant,
                                      ),
                                    ),
                                ],
                              ),
                            ],
                          ),
                        ),
                      ),
                    );
                  },
                ),
              ],
            ),
          ),
          if (state.error != null) ...[
            const SizedBox(height: 12),
            Container(
              padding: const EdgeInsets.all(14),
              decoration: BoxDecoration(
                color: colors.errorContainer,
                borderRadius: BorderRadius.circular(14),
              ),
              child: Text(
                state.error!,
                style: TextStyle(color: colors.onErrorContainer),
              ),
            ),
          ],
          const SizedBox(height: 14),
          // Monthly summary synced with backend
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              Chip(label: Text('Hadir: ${state.summary.hadir}')),
              Chip(label: Text('Terlambat: ${state.summary.terlambat}')),
              Chip(label: Text('Izin: ${state.summary.izin}')),
              Chip(label: Text('Sakit: ${state.summary.sakit}')),
              Chip(label: Text('Cuti: ${state.summary.cuti}')),
              Chip(label: Text('Alpha: ${state.summary.alpha}')),
            ],
          ),
          const SizedBox(height: 14),
          // Selected date detail card
          M3ECard(
            variant: M3ECardVariant.outlined,
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  spacing: 8,
                  runSpacing: 6,
                  children: [
                    Text(
                      _formatFullDate(state.selectedDate),
                      style: theme.textTheme.titleSmall?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                    ),
                    Chip(
                      label: Text(
                        selectedHoliday != null
                            ? 'Hari Libur'
                            : selectedIsWorkingDay
                                ? 'Hari Kerja'
                                : 'Libur Rutin',
                      ),
                      backgroundColor: selectedHoliday != null
                          ? colors.errorContainer
                          : selectedIsWorkingDay
                              ? colors.primaryContainer
                              : colors.surfaceContainerHighest,
                    ),
                  ],
                ),
                if (selectedHoliday != null) ...[
                  const SizedBox(height: 8),
                  Row(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Icon(
                        Icons.event_busy_rounded,
                        size: 18,
                        color: colors.error,
                      ),
                      const SizedBox(width: 8),
                      Expanded(
                        child: Text(
                          selectedHoliday.description,
                          style: theme.textTheme.bodyMedium?.copyWith(
                            color: colors.onErrorContainer,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ],
                  ),
                ],
                const SizedBox(height: 10),
                if (selectedRecord != null)
                  Wrap(
                    alignment: WrapAlignment.spaceBetween,
                    crossAxisAlignment: WrapCrossAlignment.center,
                    spacing: 8,
                    runSpacing: 8,
                    children: [
                      Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            'Status Presensi: ${selectedRecord.status}'
                            '${selectedRecord.lateMinutes > 0 ? " (+${selectedRecord.lateMinutes} menit)" : ""}',
                            style: theme.textTheme.bodyMedium?.copyWith(
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                          const SizedBox(height: 2),
                          Text(
                            'Masuk ${_formatClock(selectedRecord.checkInAt)} • '
                            'Pulang ${_formatClock(selectedRecord.checkOutAt)}',
                            style: theme.textTheme.bodySmall?.copyWith(
                              color: colors.onSurfaceVariant,
                            ),
                          ),
                        ],
                      ),
                      Container(
                        padding: const EdgeInsets.symmetric(
                          horizontal: 10,
                          vertical: 4,
                        ),
                        decoration: BoxDecoration(
                          color: _statusColor(selectedRecord.status, colors)
                              .withValues(alpha: 0.16),
                          borderRadius: BorderRadius.circular(999),
                        ),
                        child: Text(
                          selectedRecord.status,
                          style: theme.textTheme.labelSmall?.copyWith(
                            fontWeight: FontWeight.w700,
                            color: _statusColor(selectedRecord.status, colors),
                          ),
                        ),
                      ),
                    ],
                  )
                else
                  Text(
                    selectedHoliday != null
                        ? 'Tidak ada kewajiban presensi pada hari libur sekolah.'
                        : selectedIsWorkingDay
                            ? 'Belum ada catatan presensi pada tanggal ini.'
                            : 'Hari libur rutin sesuai jadwal kerja sekolah.',
                    style: theme.textTheme.bodySmall?.copyWith(
                      color: colors.onSurfaceVariant,
                    ),
                  ),
              ],
            ),
          ),
          const SizedBox(height: 14),
          // Holidays list for the current month
          Text(
            'Hari Libur Bulan ${_monthNames[state.month - 1]}',
            style: theme.textTheme.titleMedium?.copyWith(
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: 8),
          if (monthHolidays.isEmpty)
            M3ECard(
              variant: M3ECardVariant.filled,
              padding: const EdgeInsets.all(14),
              child: Text(
                'Tidak ada hari libur terdaftar pada bulan ini.',
                style: theme.textTheme.bodySmall?.copyWith(
                  color: colors.onSurfaceVariant,
                ),
              ),
            )
          else
            ...monthHolidays.map(
              (h) => Padding(
                padding: const EdgeInsets.only(bottom: 8),
                child: M3ECard(
                  variant: M3ECardVariant.outlined,
                  padding: const EdgeInsets.all(14),
                  onPressed: () => notifier.selectDate(h.holidayDate),
                  child: Row(
                    children: [
                      Icon(Icons.event_rounded, color: colors.error, size: 20),
                      const SizedBox(width: 12),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            Text(
                              h.description,
                              style: theme.textTheme.titleSmall?.copyWith(
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                            Text(
                              _formatFullDate(h.holidayDate),
                              style: theme.textTheme.bodySmall?.copyWith(
                                color: colors.onSurfaceVariant,
                              ),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _LegendDot extends StatelessWidget {
  const _LegendDot({required this.color, required this.label});

  final Color color;
  final String label;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        _StatusDot(color: color),
        const SizedBox(width: 5),
        Text(
          label,
          style: Theme.of(context).textTheme.labelSmall?.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
        ),
      ],
    );
  }
}

class _StatusDot extends StatelessWidget {
  const _StatusDot({required this.color});

  final Color color;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 7,
      height: 7,
      decoration: BoxDecoration(color: color, shape: BoxShape.circle),
    );
  }
}
