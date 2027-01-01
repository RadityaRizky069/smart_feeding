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

DateTime _wib(DateTime utc) => utc.toUtc().add(const Duration(hours: 7));

/// Contoh: `30 Des 2026, 14:20 WIB`.
String fmtWibDateTime(DateTime? utc) {
  if (utc == null) return '-';
  final l = _wib(utc);
  return '${l.day} ${_bulan[l.month - 1]} ${l.year}, ${_two(l.hour)}:${_two(l.minute)} WIB';
}

/// Label sumbu ember waktu WIB: `14:00` untuk ember jam, `30/12` untuk ember hari.
String fmtBucketAxis(DateTime? utc, {required bool hourly}) {
  if (utc == null) return '';
  final l = _wib(utc);
  return hourly ? '${_two(l.hour)}:00' : '${_two(l.day)}/${_two(l.month)}';
}

/// Keterangan lengkap ember waktu WIB: `30/12/2026 14:00 WIB` atau `30/12/2026 WIB`.
String fmtBucketFull(DateTime? utc, {required bool hourly}) {
  if (utc == null) return '-';
  final l = _wib(utc);
  final date = '${_two(l.day)}/${_two(l.month)}/${l.year}';
  return hourly ? '$date ${_two(l.hour)}:00 WIB' : '$date WIB';
}
