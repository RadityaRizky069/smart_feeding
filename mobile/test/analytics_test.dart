import 'package:aquasense_mobile/core/utils/time_fmt.dart';
import 'package:aquasense_mobile/models/analytics.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('SensorSummaryResponse mem-parsing ringkasan puncak, bucket, dan metrik null', () {
    final res = SensorSummaryResponse.fromJson({
      'period': '7d',
      'from': '2026-12-26T10:00:00Z',
      'to': '2027-01-02T10:00:00Z',
      'covered_from': '2026-12-26T10:00:00Z',
      'complete': true,
      'metrics': [
        {
          'metric': 'temperature',
          'unit': '°C',
          'max': {'value': 33.5, 'recorded_at': '2026-12-30T03:15:00Z'},
          'min': {'value': 25.0, 'recorded_at': '2026-12-27T01:00:00Z'},
          'avg': 28.4,
          'count': 120,
          'series': [
            {
              'bucket_start': '2026-12-29T17:00:00Z',
              'count': 96,
              'max': 33.5,
              'min': 29.0,
              'avg': 31.25,
            },
            {
              'bucket_start': '2026-12-30T17:00:00Z',
              'count': 0,
              'max': null,
              'min': null,
              'avg': null,
            },
          ],
        },
        {
          'metric': 'tds',
          'unit': 'ppm',
          'max': null,
          'min': null,
          'avg': null,
          'count': 0,
          'series': [
            {
              'bucket_start': '2026-12-29T17:00:00Z',
              'count': 0,
              'max': null,
              'min': null,
              'avg': null,
            },
          ],
        },
      ],
    });

    expect(res.period, '7d');
    expect(res.complete, isTrue);
    expect(res.from, DateTime.utc(2026, 12, 26, 10));
    expect(res.to, DateTime.utc(2027, 1, 2, 10));
    expect(res.coveredFrom, DateTime.utc(2026, 12, 26, 10));
    expect(res.metrics, hasLength(2));

    final temp = res.metrics[0];
    expect(temp.metric, 'temperature');
    expect(temp.unit, '°C');
    expect(temp.count, 120);
    expect(temp.avg, 28.4);
    expect(temp.max!.value, 33.5);
    expect(temp.max!.recordedAt, DateTime.utc(2026, 12, 30, 3, 15));
    expect(temp.min!.value, 25.0);
    expect(temp.series, hasLength(2));
    expect(temp.series[0].bucketStart, DateTime.utc(2026, 12, 29, 17));
    expect(temp.series[0].count, 96);
    expect(temp.series[0].max, 33.5);
    expect(temp.series[0].min, 29.0);
    expect(temp.series[0].avg, 31.25);
    expect(temp.series[1].count, 0);
    expect(temp.series[1].max, isNull);
    expect(temp.series[1].min, isNull);
    expect(temp.series[1].avg, isNull);

    final tds = res.metrics[1];
    expect(tds.max, isNull);
    expect(tds.min, isNull);
    expect(tds.avg, isNull);
    expect(tds.count, 0);
    expect(tds.series[0].max, isNull);
  });

  test('covered_from null diterima sebagai data belum lengkap', () {
    final res = SensorSummaryResponse.fromJson({
      'period': '24h',
      'from': '2027-01-01T10:00:00Z',
      'to': '2027-01-02T10:00:00Z',
      'covered_from': null,
      'complete': false,
      'metrics': [],
    });

    expect(res.period, '24h');
    expect(res.complete, isFalse);
    expect(res.coveredFrom, isNull);
    expect(res.metrics, isEmpty);
  });

  test(
    'bucketTicks memilih label merata dan tetap menyertakan ember terakhir',
    () {
      expect(bucketTicks(0), isEmpty);
      expect(bucketTicks(1), [0]);
      expect(bucketTicks(25), [0, 5, 10, 15, 20, 24]);
      expect(bucketTicks(8), [0, 2, 4, 7]);
      expect(bucketTicks(31), [0, 7, 14, 21, 30]);
      for (final n in [8, 25, 31]) {
        final ticks = bucketTicks(n);
        expect(ticks.last, n - 1);
        expect(ticks.toSet().length, ticks.length);
        for (var i = 1; i < ticks.length; i++) {
          expect(ticks[i], greaterThan(ticks[i - 1]));
        }
      }
    },
  );

  test('format waktu puncak dan ember memakai WIB', () {
    final peak = DateTime.utc(2026, 12, 30, 3, 15);
    expect(fmtWibDateTime(peak), '30 Des 2026, 10:15 WIB');
    final bucket = DateTime.utc(2026, 12, 29, 17);
    expect(fmtBucketAxis(bucket, hourly: true), '00:00');
    expect(fmtBucketAxis(bucket, hourly: false), '30/12');
    expect(fmtBucketFull(bucket, hourly: true), '30/12/2026 00:00 WIB');
    expect(fmtBucketFull(bucket, hourly: false), '30/12/2026 WIB');
  });
}
