/// Format waktu ringkas (tanpa dependensi intl).
library;

const _bulan = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'Mei',
  'Jun',
  'Jul',
  'Agu',
  'Sep',
  'Okt',
  'Nov',
  'Des',
];

String _two(int n) => n.toString().padLeft(2, '0');

/// Contoh: `8 Des, 14:32` (waktu perangkat).
String fmtDateTime(DateTime? utc) {
  if (utc == null) return '—';
  final l = utc.toLocal();
  return '${l.day} ${_bulan[l.month - 1]}, ${_two(l.hour)}:${_two(l.minute)}';
}

/// Contoh: `14:32`.
String fmtTime(DateTime? utc) {
  if (utc == null) return '—';
  final l = utc.toLocal();
  return '${_two(l.hour)}:${_two(l.minute)}';
}
