import 'json.dart';

/// `MetricExtreme`: nilai ekstrem (puncak atau terendah) beserta waktu kejadian UTC.
class MetricExtreme {
  const MetricExtreme({required this.value, this.recordedAt});

  final double value;
  final DateTime? recordedAt;

  factory MetricExtreme.fromJson(Map<String, dynamic> j) =>
      MetricExtreme(value: dbl0(j['value']), recordedAt: dt(j['recorded_at']));
}

/// `MetricBucket`: agregat satu ember jam (24h) atau hari (7d/30d) menurut WIB.
class MetricBucket {
  const MetricBucket({
    this.bucketStart,
    required this.count,
    this.max,
    this.min,
    this.avg,
  });

  final DateTime? bucketStart;
  final int count;
  final double? max;
  final double? min;
  final double? avg;

  factory MetricBucket.fromJson(Map<String, dynamic> j) => MetricBucket(
    bucketStart: dt(j['bucket_start']),
    count: int0(j['count']),
    max: dbl(j['max']),
    min: dbl(j['min']),
    avg: dbl(j['avg']),
  );
}

/// `MetricSummary`: ringkasan satu metrik sensor pada rentang 24h/7d/30d.
class MetricSummary {
  const MetricSummary({
    required this.metric,
    required this.unit,
    this.max,
    this.min,
    this.avg,
    required this.count,
    required this.series,
  });

  final String metric;
  final String unit;
  final MetricExtreme? max;
  final MetricExtreme? min;
  final double? avg;
  final int count;
  final List<MetricBucket> series;

  factory MetricSummary.fromJson(Map<String, dynamic> j) => MetricSummary(
    metric: str0(j['metric']),
    unit: str0(j['unit']),
    max: _extreme(j['max']),
    min: _extreme(j['min']),
    avg: dbl(j['avg']),
    count: int0(j['count']),
    series: mapList(j['series']).map(MetricBucket.fromJson).toList(),
  );

  static MetricExtreme? _extreme(dynamic v) =>
      v is Map<String, dynamic> ? MetricExtreme.fromJson(v) : null;
}

/// `SensorSummaryResponse` untuk GET /api/sensors/summary?period=24h|7d|30d
class SensorSummaryResponse {
  const SensorSummaryResponse({
    required this.period,
    this.from,
    this.to,
    this.coveredFrom,
    required this.complete,
    required this.metrics,
  });

  final String period;
  final DateTime? from;
  final DateTime? to;
  final DateTime? coveredFrom;
  final bool complete;
  final List<MetricSummary> metrics;

  factory SensorSummaryResponse.fromJson(Map<String, dynamic> j) =>
      SensorSummaryResponse(
        period: str0(j['period']),
        from: dt(j['from']),
        to: dt(j['to']),
        coveredFrom: dt(j['covered_from']),
        complete: bool0(j['complete']),
        metrics: mapList(j['metrics']).map(MetricSummary.fromJson).toList(),
      );
}

/// Indeks ember yang label sumbu waktunya perlu ditampilkan, dipilih merata
/// dan selalu menyertakan ember terakhir tanpa menumpuk label di ujung kanan.
List<int> bucketTicks(int length, {int maxTicks = 5}) {
  if (length <= 0) return const [];
  final raw = (length / maxTicks).ceil();
  final step = raw < 1 ? 1 : raw;
  final ticks = <int>[for (var i = 0; i < length; i += step) i];
  final last = ticks.last;
  if (last != length - 1) {
    if (length - 1 - last > step / 2) {
      ticks.add(length - 1);
    } else {
      ticks[ticks.length - 1] = length - 1;
    }
  }
  return ticks;
}
