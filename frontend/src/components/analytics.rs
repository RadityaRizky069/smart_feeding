use crate::components::chart::{BucketPoint, SvgBucketChart};
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::thingspeak::{Metric, METRICS};
use aquasense_shared::{MetricSummary, SensorSummaryResponse};
use chrono::{DateTime, Duration, Utc};
use leptos::prelude::*;
use leptos::task::spawn_local;

const PERIODS: [(&str, &str); 3] = [("24h", "24 Jam"), ("7d", "7 Hari"), ("30d", "30 Hari")];

fn metric_meta(key: &str) -> &'static Metric {
    METRICS
        .iter()
        .find(|meta| meta.key == key)
        .unwrap_or(&METRICS[0])
}

fn wib(dt: DateTime<Utc>) -> DateTime<Utc> {
    dt + Duration::hours(7)
}

fn fmt_wib(dt: DateTime<Utc>, pattern: &str) -> String {
    wib(dt).format(pattern).to_string()
}

fn peak_time_label(dt: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let local = wib(dt);
    let today = wib(now).date_naive();
    let day = local.date_naive();
    if day == today {
        format!("Hari ini, {} WIB", local.format("%H:%M"))
    } else if Some(day) == today.pred_opt() {
        format!("Kemarin, {} WIB", local.format("%H:%M"))
    } else {
        format!("{} WIB", local.format("%d/%m/%Y %H:%M"))
    }
}

fn bucket_points(metric: &MetricSummary, period: &str) -> Vec<BucketPoint> {
    metric
        .series
        .iter()
        .map(|bucket| {
            let local = wib(bucket.bucket_start);
            let (label, tooltip) = if period == "24h" {
                (
                    local.format("%H:00").to_string(),
                    format!("{} WIB", local.format("%d/%m/%Y %H:00")),
                )
            } else {
                (
                    local.format("%d/%m").to_string(),
                    format!("{} WIB", local.format("%d/%m/%Y")),
                )
            };
            BucketPoint {
                label,
                tooltip,
                max: bucket.max,
                min: bucket.min,
                avg: bucket.avg,
                count: bucket.count,
            }
        })
        .collect()
}

#[component]
pub fn PeakAnalytics() -> impl IntoView {
    let period = RwSignal::new("24h".to_string());
    let summary = RwSignal::new(None::<SensorSummaryResponse>);
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let request_id = RwSignal::new(0u64);
    let refresh = RwSignal::new(0u32);

    if let Ok(timer) = set_interval_with_handle(
        move || refresh.update(|n| *n += 1),
        std::time::Duration::from_secs(120),
    ) {
        on_cleanup(move || timer.clear());
    }

    Effect::new(move |_| {
        let p = period.get();
        refresh.track();
        let id = request_id.get_untracked() + 1;
        request_id.set(id);
        spawn_local(async move {
            let result = crate::api::fetch_sensor_summary(&p).await;
            if request_id.try_get_untracked() != Some(id) {
                return;
            }
            loading.set(false);
            match result {
                Ok(res) => {
                    error.set(None);
                    summary.set(Some(res));
                }
                Err(e) => error.set(Some(e)),
            }
        });
    });

    view! {
        <section class="col sensor-history peak-analytics" aria-label="Ringkasan puncak sensor">
            <div class="row-wrap" style="justify-content: space-between;">
                <div class="peak-lead">
                    <h2 class="section-title">"Puncak & rentang metrik"</h2>
                    <p class="text-xs muted">
                        "Nilai puncak, terendah, dan rata-rata seluruh pembacaan sensor pada jendela bergulir WIB."
                    </p>
                </div>
                <div class="row-wrap">
                    <div class="tabs" role="group" aria-label="Periode ringkasan">
                        {PERIODS.into_iter().map(|(p, label)| view! {
                            <button
                                type="button"
                                aria-pressed=move || if period.get() == p { "true" } else { "false" }
                                class=move || if period.get() == p { "tab-btn active" } else { "tab-btn" }
                                on:click=move |_| {
                                    if period.get_untracked() == p {
                                        return;
                                    }
                                    summary.set(None);
                                    error.set(None);
                                    loading.set(true);
                                    period.set(p.to_string());
                                }
                            >{label}</button>
                        }).collect_view()}
                    </div>
                    <button
                        type="button"
                        class="btn btn-sm"
                        on:click=move |_| {
                            error.set(None);
                            loading.set(true);
                            refresh.update(|n| *n += 1);
                        }
                    >
                        <Icon name="refresh" size=15 />
                        "Segarkan"
                    </button>
                </div>
            </div>

            {move || error.get().map(|msg| view! {
                <div class="stale-banner">
                    <span>{msg}</span>
                    <button
                        type="button"
                        class="btn btn-sm"
                        on:click=move |_| {
                            error.set(None);
                            loading.set(true);
                            refresh.update(|n| *n += 1);
                        }
                    >"Coba lagi"</button>
                </div>
            })}

            {move || (loading.get() && summary.with(|s| s.is_some())).then(|| view! {
                <span class="text-xs muted" role="status">"Memuat ulang ringkasan puncak..."</span>
            })}

            {move || {
                let res = summary.get()?;
                if res.complete {
                    return None;
                }
                let detail = match res.covered_from {
                    Some(at) => format!(
                        "Data belum lengkap. Riwayat ThingSpeak untuk jendela ini baru tersedia mulai {} WIB.",
                        fmt_wib(at, "%d/%m/%Y %H:%M")
                    ),
                    None => "Data belum lengkap. Riwayat ThingSpeak untuk jendela ini belum dapat dimuat.".to_string(),
                };
                Some(view! {
                    <div class="safety-banner" role="status">
                        <span>{detail}</span>
                    </div>
                })
            }}

            {move || {
                if loading.get() && summary.with(|s| s.is_none()) {
                    return view! {
                        <div class="peak-grid" aria-busy="true">
                            {(0..6).map(|_| view! { <div class="skeleton" style="height: 330px;"></div> }).collect_view()}
                        </div>
                    }.into_any();
                }
                let Some(res) = summary.get() else {
                    let message = if loading.get() {
                        "Memuat ringkasan puncak..."
                    } else {
                        "Ringkasan puncak belum dapat ditampilkan."
                    };
                    return view! {
                        <div class="empty-state">
                            <div class="text-sm muted">{message}</div>
                        </div>
                    }.into_any();
                };

                let now = Utc::now();
                let from_wib = fmt_wib(res.from, "%d/%m/%Y %H:%M");
                let to_wib = fmt_wib(res.to, "%d/%m/%Y %H:%M");
                let coverage = match res.covered_from {
                    Some(at) if at > res.from + Duration::minutes(30) => format!(
                        "Jendela {from_wib} sampai {to_wib} WIB. Pembacaan tersedia mulai {} WIB.",
                        fmt_wib(at, "%d/%m/%Y %H:%M")
                    ),
                    _ => format!("Jendela {from_wib} sampai {to_wib} WIB."),
                };

                if res.covered_from.is_none() {
                    return view! {
                        <div class="col" style="gap: 10px;">
                            <span class="text-xs muted">{coverage}</span>
                            <GlassCard>
                                <div class="empty-state">
                                    <div style="font-weight: 600;">"Belum ada pembacaan sensor pada rentang ini."</div>
                                    <div class="text-xs muted">
                                        "Riwayat akan terisi otomatis setelah data ThingSpeak tersedia."
                                    </div>
                                </div>
                            </GlassCard>
                        </div>
                    }.into_any();
                }

                let period_name = res.period.clone();
                let bucket_noun = if res.period == "24h" { "jam" } else { "hari" };
                view! {
                    <div class="col" style="gap: 12px;">
                        <span class="text-xs muted">{coverage}</span>
                        <div class="peak-grid">
                            {res.metrics.iter().map(|metric| {
                                let meta = metric_meta(&metric.metric);
                                let title = meta.title;
                                let icon = meta.icon;
                                let color = meta.color;
                                let unit = metric.unit.clone();
                                let has_data = metric.max.is_some();
                                let (peak_text, peak_when) = match &metric.max {
                                    Some(ext) => (format!("{:.1}", ext.value), peak_time_label(ext.recorded_at, now)),
                                    None => ("N/A".to_string(), "Belum ada data".to_string()),
                                };
                                let min_text = metric
                                    .min
                                    .as_ref()
                                    .map(|ext| format!("{:.1}", ext.value))
                                    .unwrap_or_else(|| "-".to_string());
                                let avg_text = metric
                                    .avg
                                    .map(|v| format!("{:.1}", v))
                                    .unwrap_or_else(|| "-".to_string());
                                let sub = format!("{} · {} bacaan", unit, metric.count);
                                let pts = bucket_points(metric, &period_name);
                                let points = Signal::derive(move || pts.clone());
                                let unit_for_sig = unit.clone();
                                let unit_sig = Signal::derive(move || unit_for_sig.clone());
                                let color_sig = Signal::derive(move || color.to_string());
                                view! {
                                    <GlassCard class="peak-card">
                                        <div class="row-between">
                                            <div class="row">
                                                <div class="sensor-icon-wrap">
                                                    <Icon name=icon size=18 />
                                                </div>
                                                <div>
                                                    <div class="text-sm" style="font-weight: 500;">{title}</div>
                                                    <div class="text-xs muted">{sub}</div>
                                                </div>
                                            </div>
                                            <span class="plot-key" style:background=color></span>
                                        </div>
                                        <div class="peak-summary">
                                            <div>
                                                <div class="text-xs muted">"Puncak"</div>
                                                <div class="peak-value">
                                                    {peak_text}
                                                    {has_data.then(|| view! {
                                                        <span class="sensor-unit">{unit.clone()}</span>
                                                    })}
                                                </div>
                                                <div class="text-xs muted peak-time">{peak_when}</div>
                                            </div>
                                            <div class="peak-mini-stats">
                                                <div>
                                                    <div class="text-xs muted">"Terendah"</div>
                                                    <div class="peak-stat-value">
                                                        {min_text}
                                                        <span class="peak-stat-unit muted text-xs">{unit.clone()}</span>
                                                    </div>
                                                </div>
                                                <div>
                                                    <div class="text-xs muted">"Rata-rata"</div>
                                                    <div class="peak-stat-value">
                                                        {avg_text}
                                                        <span class="peak-stat-unit muted text-xs">{unit.clone()}</span>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                        <SvgBucketChart
                                            title=title
                                            points=points
                                            unit=unit_sig
                                            color=color_sig
                                            bucket_noun=bucket_noun
                                        />
                                    </GlassCard>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                }.into_any()
            }}
        </section>
    }
}
