/// Helper parsing JSON ringan (tanpa codegen) — bentuk mengikuti
/// serde di `shared/src/models.rs`.
library;

DateTime? dt(dynamic v) => v is String ? DateTime.tryParse(v) : null;

double? dbl(dynamic v) =>
    v is num ? v.toDouble() : (v is String ? double.tryParse(v) : null);

double dbl0(dynamic v) => dbl(v) ?? 0;

int? intOrNull(dynamic v) => v is num ? v.toInt() : null;

int int0(dynamic v) => intOrNull(v) ?? 0;

bool bool0(dynamic v) => v == true;

String str0(dynamic v) => v is String ? v : '';

String? strOrNull(dynamic v) => v is String ? v : null;

List<Map<String, dynamic>> mapList(dynamic v) =>
    v is List ? v.whereType<Map<String, dynamic>>().toList() : const [];
