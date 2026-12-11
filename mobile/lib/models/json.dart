/// Helper parsing JSON ringan (tanpa codegen) — bentuk mengikuti
/// serde di `shared/src/models.rs`.
library;

DateTime? dt(dynamic v) => v is String ? DateTime.tryParse(v) : null;

double? dbl(dynamic v) =>
    v is num ? v.toDouble() : (v is String ? double.tryParse(v) : null);

double dbl0(dynamic v, [double fallback = 0]) => dbl(v) ?? fallback;

int? intOrNull(dynamic v) => v is num ? v.toInt() : null;

int int0(dynamic v, [int fallback = 0]) => intOrNull(v) ?? fallback;

bool bool0(dynamic v) => v == true;

String str0(dynamic v, [String fallback = '']) =>
    (v is String && v.isNotEmpty) ? v : fallback;

String? strOrNull(dynamic v) => v is String ? v : null;

List<Map<String, dynamic>> mapList(dynamic v) =>
    v is List ? v.whereType<Map<String, dynamic>>().toList() : const [];
