use aquasense_shared::{
    MetricBucket, MetricExtreme, MetricSummary, SensorReading, SensorSummaryResponse,
};
use chrono::{DateTime, Duration, Utc};
use std::collections::HashSet;

const WIB_OFFSET_SECS: i64 = 7 * 3600;
const HOUR_SECS: i64 = 3600;
const DAY_SECS: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BucketKind {
    Hour,
    Day,
}

impl BucketKind {
    fn seconds(self) -> i64 {
        match self {
            BucketKind::Hour => HOUR_SECS,
            BucketKind::Day => DAY_SECS,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SummaryPeriod {
    pub name: &'static str,
    pub window: Duration,
    pub bucket: BucketKind,
}

pub fn summary_period(name: &str) -> Option<SummaryPeriod> {
    Some(match name {
        "24h" => SummaryPeriod {
            name: "24h",
            window: Duration::hours(24),
            bucket: BucketKind::Hour,
        },
        "7d" => SummaryPeriod {
            name: "7d",
            window: Duration::days(7),
            bucket: BucketKind::Day,
        },
        "30d" => SummaryPeriod {
            name: "30d",
            window: Duration::days(30),
            bucket: BucketKind::Day,
        },
        _ => return None,
    })
}

/// Awal jam atau hari WIB yang memuat `t`. WIB tidak mengenal DST, jadi offset +7 jam selalu tepat.
pub fn wib_bucket_start(t: DateTime<Utc>, bucket: BucketKind) -> DateTime<Utc> {
    let step = bucket.seconds();
    let local = t.timestamp() + WIB_OFFSET_SECS;
    let floored = local - local.rem_euclid(step);
    DateTime::from_timestamp(floored - WIB_OFFSET_SECS, 0).expect("stempel waktu WIB valid")
}

struct MetricDef {
    key: &'static str,
    unit: &'static str,
    read: fn(&SensorReading) -> Option<f64>,
}

const METRICS: [MetricDef; 6] = [
    MetricDef {
        key: "temperature",
        unit: "°C",
        read: |r| Some(r.temperature),
    },
    MetricDef {
        key: "tds",
        unit: "ppm",
        read: |r| r.tds,
    },
    MetricDef {
        key: "turbidity",
        unit: "%",
        read: |r| r.turbidity,
    },
    MetricDef {
        key: "water_level",
        unit: "%",
        read: |r| Some(r.water_level),
    },
    MetricDef {
        key: "soil_moisture",
        unit: "%",
        read: |r| r.soil_moisture,
    },
    MetricDef {
        key: "weight",
        unit: "g",
        read: |r| r.weight,
    },
];

struct Totals {
    count: u64,
    sum: f64,
    max: Option<MetricExtreme>,
    min: Option<MetricExtreme>,
}

impl Totals {
    fn push(&mut self, value: f64, at: DateTime<Utc>) {
        self.count += 1;
        self.sum += value;
        // Perbandingan ketat mempertahankan waktu paling awal saat nilai puncak kembar.
        if self.max.as_ref().is_none_or(|m| value > m.value) {
            self.max = Some(MetricExtreme {
                value,
                recorded_at: at,
            });
        }
        if self.min.as_ref().is_none_or(|m| value < m.value) {
            self.min = Some(MetricExtreme {
                value,
                recorded_at: at,
            });
        }
    }

    fn avg(&self) -> Option<f64> {
        (self.count > 0).then(|| self.sum / self.count as f64)
    }
}

struct BucketAcc {
    count: u64,
    sum: f64,
    max: Option<f64>,
    min: Option<f64>,
}

impl BucketAcc {
    fn push(&mut self, value: f64) {
        self.count += 1;
        self.sum += value;
        self.max = Some(self.max.map_or(value, |m| m.max(value)));
        self.min = Some(self.min.map_or(value, |m| m.min(value)));
    }
}

/// Agregasi dilakukan atas seluruh baris dalam rentang, bukan dari 48 titik grafik,
/// sehingga puncak asli tidak hilang terpotong proses sampling.
pub fn summarize(
    spec: &SummaryPeriod,
    from: DateTime<Utc>,
    to: DateTime<Utc>,
    rows: Vec<SensorReading>,
    complete: bool,
) -> SensorSummaryResponse {
    let mut rows: Vec<SensorReading> = rows
        .into_iter()
        .filter(|r| r.recorded_at >= from && r.recorded_at <= to)
        .collect();
    rows.sort_by_key(|r| (r.recorded_at, r.id));
    let mut seen = HashSet::new();
    rows.retain(|r| r.thingspeak_entry_id.is_none_or(|id| seen.insert(id)));
    let covered_from = rows.first().map(|r| r.recorded_at);

    let step = spec.bucket.seconds();
    let first = wib_bucket_start(from, spec.bucket);
    let last = wib_bucket_start(to, spec.bucket);
    let first_ts = first.timestamp();
    let bucket_count = ((last.timestamp() - first_ts) / step + 1).max(1) as usize;

    let metrics = METRICS
        .iter()
        .map(|def| {
            let mut totals = Totals {
                count: 0,
                sum: 0.0,
                max: None,
                min: None,
            };
            let mut buckets: Vec<BucketAcc> = (0..bucket_count)
                .map(|_| BucketAcc {
                    count: 0,
                    sum: 0.0,
                    max: None,
                    min: None,
                })
                .collect();
            for row in &rows {
                let Some(value) = (def.read)(row).filter(|v| v.is_finite()) else {
                    continue;
                };
                let index = (((row.recorded_at.timestamp() - first_ts) / step) as usize)
                    .min(bucket_count - 1);
                totals.push(value, row.recorded_at);
                buckets[index].push(value);
            }
            let avg = totals.avg();
            MetricSummary {
                metric: def.key.to_string(),
                unit: def.unit.to_string(),
                max: totals.max,
                min: totals.min,
                avg,
                count: totals.count,
                series: buckets
                    .into_iter()
                    .enumerate()
                    .map(|(i, b)| MetricBucket {
                        bucket_start: DateTime::from_timestamp(first_ts + i as i64 * step, 0)
                            .expect("ember waktu valid"),
                        count: b.count,
                        max: b.max,
                        min: b.min,
                        avg: (b.count > 0).then(|| b.sum / b.count as f64),
                    })
                    .collect(),
            }
        })
        .collect();

    SensorSummaryResponse {
        period: spec.name.to_string(),
        from,
        to,
        covered_from,
        complete,
        metrics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(id: i64, at: &str, temp: f64, tds: Option<f64>) -> SensorReading {
        SensorReading {
            id,
            device_id: "AQ-IOT-001".into(),
            temperature: temp,
            ph: None,
            tds,
            soil_moisture: Some(52.0),
            weight: Some(340.0),
            servo_angle: None,
            thingspeak_entry_id: Some(id),
            water_level: 80.0,
            turbidity: Some(6.0),
            dissolved_oxygen: None,
            leak_detected: false,
            sensor_error: false,
            is_simulated: false,
            recorded_at: at.parse().unwrap(),
        }
    }

    #[test]
    fn periods_use_rolling_windows_and_wib_buckets() {
        assert!(summary_period("1h").is_none());
        let h = summary_period("24h").unwrap();
        assert_eq!(
            (h.window, h.bucket),
            (Duration::hours(24), BucketKind::Hour)
        );
        let d = summary_period("7d").unwrap();
        assert_eq!((d.window, d.bucket), (Duration::days(7), BucketKind::Day));
        let m = summary_period("30d").unwrap();
        assert_eq!((m.window, m.bucket), (Duration::days(30), BucketKind::Day));
    }

    #[test]
    fn buckets_align_to_wib_hours_and_days() {
        let late: DateTime<Utc> = "2026-12-29T16:59:59Z".parse().unwrap(); // 23:59:59 WIB, 29 Des
        let midnight: DateTime<Utc> = "2026-12-29T17:00:00Z".parse().unwrap(); // 00:00 WIB, 30 Des
        assert_eq!(
            wib_bucket_start(late, BucketKind::Day),
            "2026-12-28T17:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!(wib_bucket_start(midnight, BucketKind::Day), midnight);
        let afternoon: DateTime<Utc> = "2026-12-29T07:20:00Z".parse().unwrap(); // 14:20 WIB
        assert_eq!(
            wib_bucket_start(afternoon, BucketKind::Hour),
            "2026-12-29T07:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!(wib_bucket_start(midnight, BucketKind::Hour), midnight);
    }

    #[test]
    fn summary_keeps_true_peaks_rolling_bounds_and_null_metrics() {
        let spec = summary_period("7d").unwrap();
        let from: DateTime<Utc> = "2026-12-01T10:00:00Z".parse().unwrap();
        let to: DateTime<Utc> = "2026-12-08T10:00:00Z".parse().unwrap();
        let rows = vec![
            reading(1, "2026-11-30T10:00:00Z", 45.0, Some(999.0)), // sebelum jendela
            reading(2, "2026-12-01T10:00:00Z", 27.0, None),        // tepat di awal jendela
            reading(3, "2026-12-02T03:00:00Z", 31.0, Some(200.0)),
            reading(3, "2026-12-02T03:00:00Z", 31.0, Some(200.0)), // entri kembar diabaikan
            reading(4, "2026-12-02T04:00:00Z", 31.0, Some(250.0)),
            reading(5, "2026-12-02T17:10:00Z", 33.5, None),
            reading(6, "2026-12-02T18:00:00Z", 29.0, None),
            reading(7, "2026-12-05T15:30:00Z", 26.0, None),
            reading(8, "2026-12-07T17:30:00Z", 25.0, Some(180.0)),
            reading(9, "2026-12-08T10:00:01Z", 50.0, Some(999.0)), // setelah jendela
        ];
        let res = summarize(&spec, from, to, rows, true);
        assert_eq!(res.period, "7d");
        assert!(res.complete);
        assert_eq!(res.covered_from, Some(from));
        assert_eq!(
            res.metrics
                .iter()
                .map(|m| m.metric.as_str())
                .collect::<Vec<_>>(),
            [
                "temperature",
                "tds",
                "turbidity",
                "water_level",
                "soil_moisture",
                "weight"
            ]
        );

        let temp = &res.metrics[0];
        assert_eq!(temp.unit, "°C");
        assert_eq!(temp.count, 7);
        let max = temp.max.as_ref().unwrap();
        assert_eq!(max.value, 33.5);
        assert_eq!(
            max.recorded_at,
            "2026-12-02T17:10:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!(temp.min.as_ref().unwrap().value, 25.0);
        assert!((temp.avg.unwrap() - 202.5 / 7.0).abs() < 1e-9);
        assert_eq!(temp.series.len(), 8);
        assert_eq!(
            temp.series[0].bucket_start,
            "2026-11-30T17:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!((temp.series[0].count, temp.series[0].max), (1, Some(27.0)));
        // Ember 3 Des WIB menyimpan nilai tertinggi asli, bukan rata-rata.
        let day3 = &temp.series[2];
        assert_eq!(
            day3.bucket_start,
            "2026-12-02T17:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!(
            (day3.count, day3.max, day3.min),
            (2, Some(33.5), Some(29.0))
        );
        assert!((day3.avg.unwrap() - 31.25).abs() < 1e-9);
        assert_eq!(temp.series.last().unwrap().count, 1);

        let tds = &res.metrics[1];
        assert_eq!(tds.unit, "ppm");
        assert_eq!(tds.count, 3);
        assert_eq!(tds.max.as_ref().unwrap().value, 250.0);
        assert_eq!(tds.min.as_ref().unwrap().value, 180.0);
        assert!((tds.avg.unwrap() - 210.0).abs() < 1e-9);
        assert_eq!(
            tds.max.as_ref().unwrap().recorded_at,
            "2026-12-02T04:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
        assert_eq!((tds.series[4].count, tds.series[4].max), (0, None));
        assert_eq!((tds.series[1].count, tds.series[1].max), (2, Some(250.0)));

        assert_eq!(res.metrics[3].metric, "water_level");
        assert_eq!(res.metrics[3].count, 7);
    }

    #[test]
    fn ties_keep_the_earliest_peak_timestamp() {
        let spec = summary_period("24h").unwrap();
        let to: DateTime<Utc> = "2026-12-29T10:30:00Z".parse().unwrap();
        let from = to - spec.window;
        let rows = vec![
            reading(1, "2026-12-29T03:00:00Z", 30.0, None),
            reading(2, "2026-12-29T05:00:00Z", 30.0, None),
        ];
        let res = summarize(&spec, from, to, rows, true);
        let peak = res.metrics[0].max.as_ref().unwrap();
        assert_eq!(
            peak.recorded_at,
            "2026-12-29T03:00:00Z".parse::<DateTime<Utc>>().unwrap()
        );
    }

    #[test]
    fn empty_rows_keep_six_metrics_with_empty_buckets() {
        let spec = summary_period("24h").unwrap();
        let to: DateTime<Utc> = "2026-12-29T10:30:00Z".parse().unwrap();
        let from = to - spec.window;
        let res = summarize(&spec, from, to, vec![], false);
        assert!(!res.complete);
        assert!(res.covered_from.is_none());
        assert_eq!(res.metrics.len(), 6);
        for m in &res.metrics {
            assert_eq!(m.count, 0);
            assert!(m.max.is_none() && m.min.is_none() && m.avg.is_none());
            // Jendela 24 jam yang tidak sejajar jam penuh menyentuh 25 ember jam WIB.
            assert_eq!(m.series.len(), 25);
            assert!(m.series.iter().all(|b| b.count == 0 && b.max.is_none()));
        }
    }
}
