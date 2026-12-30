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

String fmtSensorTime(DateTime? utc) {
  if (utc == null) return '-';
  final t = utc.toUtc().add(const Duration(hours: 7));
  return '${_two(t.hour)}:${_two(t.minute)}:${_two(t.second)} WIB';
}

/// Contoh: `8 Des, 14:32` (waktu perangkat).
String fmtDateTime(DateTime? utc, {bool wib = false}) {
  if (utc == null) return '—';
  final l = wib ? utc.toUtc().add(const Duration(hours: 7)) : utc.toLocal();
  return '${l.day} ${_bulan[l.month - 1]}, ${_two(l.hour)}:${_two(l.minute)}';
}

/// Contoh: `14:32`.
String fmtTime(DateTime? utc) {
  if (utc == null) return '—';
  final l = utc.toLocal();
  return '${_two(l.hour)}:${_two(l.minute)}';
}
