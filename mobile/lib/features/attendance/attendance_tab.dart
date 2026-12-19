import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ui/responsive.dart';
import 'attendance_provider.dart';

class AttendanceTab extends ConsumerWidget {
  const AttendanceTab({super.key});

  String _formatClock(String? iso) {
    if (iso == null) return '-';
    final dt = DateTime.tryParse(iso)?.toLocal();
    if (dt == null) return iso;
    final hh = dt.hour.toString().padLeft(2, '0');
    final mm = dt.minute.toString().padLeft(2, '0');
    return '$hh:$mm';
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final state = ref.watch(attendanceProvider);
    final colors = Theme.of(context).colorScheme;
    final att = state.attendance;
    final canCheckIn = att == null || att.checkInAt == null;
    final canCheckOut = att != null && att.checkInAt != null && att.checkOutAt == null;

    final inRange = !state.geofenceEnabled ||
        (state.currentDistanceM != null && state.currentDistanceM! <= state.radiusMeters);

    return RefreshIndicator(
      onRefresh: () => ref.read(attendanceProvider.notifier).loadToday(),
      child: ListView(
        padding: ResponsiveLayout.listPadding(context),
        children: [
          if (state.school != null)
            M3ECard(
              variant: M3ECardVariant.filled,
              padding: const EdgeInsets.all(16),
              child: Row(
                children: [
                  CircleAvatar(
                    backgroundColor: colors.primaryContainer,
                    child: Icon(Icons.school_rounded, color: colors.onPrimaryContainer),
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(
                          state.school!.schoolName,
                          style: Theme.of(context).textTheme.titleMedium?.copyWith(
                                fontWeight: FontWeight.w700,
                              ),
                        ),
                        Text(
                          '${state.school!.city} • Batas Masuk ${state.checkInDeadline.substring(0, 5)}',
                          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                color: colors.onSurfaceVariant,
                              ),
                        ),
                      ],
                    ),
                  ),
                ],
              ),
            ),
          const SizedBox(height: 14),
          M3ECard(
            variant: M3ECardVariant.outlined,
            padding: const EdgeInsets.all(18),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Wrap(
                  alignment: WrapAlignment.spaceBetween,
                  crossAxisAlignment: WrapCrossAlignment.center,
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    Text(
                      'Status Lokasi & GPS',
                      style: Theme.of(context).textTheme.titleSmall?.copyWith(
                            fontWeight: FontWeight.w700,
                          ),
                    ),
                    Chip(
                      label: Text(
                        state.geofenceEnabled
                            ? 'Lock Location (${state.radiusMeters}m)'
                            : 'Geofence Bebas',
                      ),
                    ),
                  ],
                ),
                const SizedBox(height: 10),
                Text(
                  state.currentDistanceM == null
                      ? 'Mengukur jarak GPS ke sekolah...'
                      : 'Jarak saat ini: ${state.currentDistanceM!.toStringAsFixed(0)} meter '
                          '${inRange ? "(Dalam radius)" : "(Di luar radius)"}',
                  style: Theme.of(context).textTheme.bodyLarge?.copyWith(
                        fontWeight: FontWeight.w600,
                        color: inRange ? colors.primary : colors.error,
                      ),
                ),
                if (state.gpsAccuracyM != null)
                  Text(
                    'Akurasi GPS: ±${state.gpsAccuracyM!.toStringAsFixed(1)}m'
                    '${state.isMocked ? " • MOCK GPS TERDETEKSI!" : ""}',
                    style: Theme.of(context).textTheme.bodySmall?.copyWith(
                          color: state.isMocked ? colors.error : colors.onSurfaceVariant,
                        ),
                  ),
                const SizedBox(height: 10),
                M3EButton.icon(
                  onPressed: state.submitting
                      ? null
                      : () => ref.read(attendanceProvider.notifier).refreshDistance(),
                  style: M3EButtonStyle.tonal,
                  size: M3EButtonSize.sm,
                  icon: const Icon(Icons.my_location_rounded),
                  label: const Text('Perbarui Lokasi GPS'),
                ),
              ],
            ),
          ),
          const SizedBox(height: 14),
          if (state.message != null)
            Padding(
              padding: const EdgeInsets.only(bottom: 12),
              child: MaterialBanner(
                content: Text(state.message!),
                backgroundColor: colors.primaryContainer,
                actions: [
                  TextButton(
                    onPressed: () => ref.read(attendanceProvider.notifier).loadToday(),
                    child: const Text('OK'),
                  ),
                ],
              ),
            ),
          if (state.error != null)
            Padding(
              padding: const EdgeInsets.only(bottom: 12),
              child: Container(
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
            ),
          M3ECard(
            variant: M3ECardVariant.elevated,
            padding: const EdgeInsets.all(20),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Kehadiran Hari Ini (${state.todayDate})',
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                ),
                const SizedBox(height: 12),
                Row(
                  children: [
                    Expanded(
                      child: _TimeTile(
                        label: 'Check-In',
                        value: _formatClock(att?.checkInAt),
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: _TimeTile(
                        label: 'Check-Out',
                        value: _formatClock(att?.checkOutAt),
                      ),
                    ),
                  ],
                ),
                if (att != null) ...[
                  const SizedBox(height: 10),
                  Text(
                    'Status: ${att.status}${att.lateMinutes > 0 ? " (+${att.lateMinutes} menit)" : ""}',
                    style: Theme.of(context).textTheme.bodyMedium?.copyWith(
                          fontWeight: FontWeight.w600,
                        ),
                  ),
                ],
                const SizedBox(height: 18),
                M3EButton.icon(
                  onPressed: (state.submitting || !canCheckIn)
                      ? null
                      : () => ref.read(attendanceProvider.notifier).checkIn(),
                  style: M3EButtonStyle.filled,
                  size: M3EButtonSize.lg,
                  icon: const Icon(Icons.login_rounded),
                  label: Text(
                    state.submitting
                        ? 'Memproses...'
                        : canCheckIn
                            ? 'Tap Check-In Sekarang'
                            : 'Sudah Check-In',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                const SizedBox(height: 10),
                M3EButton.icon(
                  onPressed: (state.submitting || !canCheckOut)
                      ? null
                      : () => ref.read(attendanceProvider.notifier).checkOut(),
                  style: M3EButtonStyle.tonal,
                  size: M3EButtonSize.lg,
                  icon: const Icon(Icons.logout_rounded),
                  label: Text(
                    att?.checkOutAt != null
                        ? 'Sudah Check-Out'
                        : 'Tap Check-Out Pulang',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _TimeTile extends StatelessWidget {
  const _TimeTile({required this.label, required this.value});

  final String label;
  final String value;

  @override
  Widget build(BuildContext context) {
    final colors = Theme.of(context).colorScheme;
    return Container(
      padding: const EdgeInsets.all(14),
      decoration: BoxDecoration(
        color: colors.surfaceContainerHighest,
        borderRadius: BorderRadius.circular(14),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            label,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: Theme.of(context).textTheme.labelMedium,
          ),
          const SizedBox(height: 4),
          FittedBox(
            fit: BoxFit.scaleDown,
            alignment: Alignment.centerLeft,
            child: Text(
              value,
              maxLines: 1,
              style: Theme.of(context).textTheme.headlineSmall?.copyWith(
                    fontWeight: FontWeight.w700,
                  ),
            ),
          ),
        ],
      ),
    );
  }
}
