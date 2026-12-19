import 'package:file_picker/file_picker.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:image_picker/image_picker.dart';
import 'package:material_3_expressive/material_3_expressive.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/ui/responsive.dart';
import 'leaves_provider.dart';

class LeavesTab extends ConsumerStatefulWidget {
  const LeavesTab({super.key});

  @override
  ConsumerState<LeavesTab> createState() => _LeavesTabState();
}

class _LeavesTabState extends ConsumerState<LeavesTab> {
  String _leaveType = 'IZIN';
  DateTime _startDate = DateTime.now();
  DateTime _endDate = DateTime.now();
  final TextEditingController _reasonCtrl = TextEditingController();
  String? _attachmentPath;
  String? _attachmentName;

  @override
  void dispose() {
    _reasonCtrl.dispose();
    super.dispose();
  }

  String _fmtDate(DateTime d) {
    final m = d.month.toString().padLeft(2, '0');
    final day = d.day.toString().padLeft(2, '0');
    return '${d.year}-$m-$day';
  }

  Future<void> _pickRange() async {
    final picked = await showDateRangePicker(
      context: context,
      firstDate: DateTime.now().subtract(const Duration(days: 30)),
      lastDate: DateTime.now().add(const Duration(days: 365)),
      initialDateRange: DateTimeRange(start: _startDate, end: _endDate),
    );
    if (picked != null) {
      setState(() {
        _startDate = picked.start;
        _endDate = picked.end;
      });
    }
  }

  Future<void> _pickPhoto() async {
    final img = await ImagePicker().pickImage(
      source: ImageSource.gallery,
      imageQuality: 85,
    );
    if (img != null) {
      setState(() {
        _attachmentPath = img.path;
        _attachmentName = img.name;
      });
    }
  }

  Future<void> _pickDocument() async {
    final files = await FilePicker.pickFiles(
      type: FileType.custom,
      allowedExtensions: ['pdf', 'jpg', 'jpeg', 'png'],
    );
    if (files.isNotEmpty && files.first.path != null) {
      setState(() {
        _attachmentPath = files.first.path;
        _attachmentName = files.first.name;
      });
    }
  }

  Future<void> _submit() async {
    final reason = _reasonCtrl.text.trim();
    if (reason.isEmpty) {
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Alasan pengajuan wajib diisi.')),
      );
      return;
    }

    final ok = await ref.read(leavesProvider.notifier).submitLeave(
          leaveType: _leaveType,
          startDate: _fmtDate(_startDate),
          endDate: _fmtDate(_endDate),
          reason: reason,
          attachmentPath: _attachmentPath,
        );

    if (ok && mounted) {
      _reasonCtrl.clear();
      setState(() {
        _attachmentPath = null;
        _attachmentName = null;
      });
      ScaffoldMessenger.of(context).showSnackBar(
        const SnackBar(content: Text('Pengajuan berhasil dikirim.')),
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(leavesProvider);
    final colors = Theme.of(context).colorScheme;
    final isCompact = ResponsiveLayout.isCompact(context);

    return RefreshIndicator(
      onRefresh: () => ref.read(leavesProvider.notifier).loadLeaves(),
      child: ListView(
        padding: ResponsiveLayout.listPadding(context),
        children: [
          M3ECard(
            variant: M3ECardVariant.elevated,
            padding: const EdgeInsets.all(18),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                Text(
                  'Ajukan Cuti / Izin / Sakit',
                  style: Theme.of(context).textTheme.titleMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                      ),
                ),
                const SizedBox(height: 12),
                SegmentedButton<String>(
                  showSelectedIcon: !isCompact,
                  segments: const [
                    ButtonSegment(
                      value: 'IZIN',
                      label: Text('Izin', maxLines: 1, softWrap: false, overflow: TextOverflow.ellipsis),
                    ),
                    ButtonSegment(
                      value: 'SAKIT',
                      label: Text('Sakit', maxLines: 1, softWrap: false, overflow: TextOverflow.ellipsis),
                    ),
                    ButtonSegment(
                      value: 'CUTI',
                      label: Text('Cuti', maxLines: 1, softWrap: false, overflow: TextOverflow.ellipsis),
                    ),
                  ],
                  selected: {_leaveType},
                  onSelectionChanged: (s) => setState(() => _leaveType = s.first),
                ),
                const SizedBox(height: 12),
                OutlinedButton.icon(
                  onPressed: _pickRange,
                  icon: const Icon(Icons.date_range_rounded),
                  label: Text(
                    '${_fmtDate(_startDate)} s.d. ${_fmtDate(_endDate)}',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
                const SizedBox(height: 12),
                TextField(
                  controller: _reasonCtrl,
                  maxLines: 3,
                  decoration: const InputDecoration(
                    labelText: 'Alasan Pengajuan',
                    border: OutlineInputBorder(),
                  ),
                ),
                const SizedBox(height: 12),
                Wrap(
                  spacing: 8,
                  runSpacing: 8,
                  children: [
                    OutlinedButton.icon(
                      onPressed: _pickPhoto,
                      icon: const Icon(Icons.photo_library_outlined),
                      label: const Text('Pilih Foto'),
                    ),
                    OutlinedButton.icon(
                      onPressed: _pickDocument,
                      icon: const Icon(Icons.attach_file_rounded),
                      label: const Text('Pilih PDF / Berkas'),
                    ),
                  ],
                ),
                if (_attachmentName != null)
                  Padding(
                    padding: const EdgeInsets.only(top: 6),
                    child: Text(
                      'Lampiran: $_attachmentName',
                      maxLines: 2,
                      overflow: TextOverflow.ellipsis,
                      style: Theme.of(context).textTheme.bodySmall,
                    ),
                  ),
                if (state.error != null) ...[
                  const SizedBox(height: 10),
                  Text(state.error!, style: TextStyle(color: colors.error)),
                ],
                const SizedBox(height: 16),
                M3EButton.icon(
                  onPressed: state.submitting ? null : _submit,
                  style: M3EButtonStyle.filled,
                  size: M3EButtonSize.md,
                  icon: const Icon(Icons.send_rounded),
                  label: Text(state.submitting ? 'Mengirim...' : 'Kirim Pengajuan'),
                ),
              ],
            ),
          ),
          const SizedBox(height: 18),
          Text(
            'Riwayat Pengajuan Saya',
            style: Theme.of(context).textTheme.titleMedium?.copyWith(
                  fontWeight: FontWeight.w700,
                ),
          ),
          const SizedBox(height: 10),
          if (state.items.isEmpty)
            const Padding(
              padding: EdgeInsets.all(24),
              child: Center(child: Text('Belum ada pengajuan cuti/izin.')),
            )
          else
            ...state.items.map((item) {
              final isHighlighted = item.id == state.highlightedLeaveId;
              return Padding(
                padding: const EdgeInsets.only(bottom: 10),
                child: M3ECard(
                  variant: isHighlighted
                      ? M3ECardVariant.filled
                      : M3ECardVariant.outlined,
                  padding: const EdgeInsets.all(14),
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
                            '${item.leaveType} • ${item.startDate} s.d. ${item.endDate}',
                            style: Theme.of(context).textTheme.titleSmall?.copyWith(
                                  fontWeight: FontWeight.w700,
                                ),
                          ),
                          Chip(label: Text(item.status)),
                        ],
                      ),
                      const SizedBox(height: 6),
                      Text(item.reason),
                      if (item.reviewNote != null && item.reviewNote!.isNotEmpty) ...[
                        const SizedBox(height: 6),
                        Text(
                          'Catatan Peninjau: ${item.reviewNote}',
                          style: Theme.of(context).textTheme.bodySmall?.copyWith(
                                color: colors.primary,
                                fontWeight: FontWeight.w600,
                              ),
                        ),
                      ],
                    ],
                  ),
                ),
              );
            }),
        ],
      ),
    );
  }
}
