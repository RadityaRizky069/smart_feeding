use crate::components::analytics::PeakAnalytics;
use crate::components::chart::{ChartPoint, SvgLineChart};
use crate::components::glass_card::GlassCard;
use crate::components::sensor_card::SensorCard;
use crate::pages::{fmt_chart_label, fmt_time_short};
use crate::state::AppStore;
use aquasense_shared::{chart_readings, chart_window, latest_chart_readings, SensorReading};
use chrono::{Duration, Utc};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[derive(Clone, Copy)]
pub struct Metric {
    pub key: &'static str,
    pub title: &'static str,
    pub unit: &'static str,
    pub icon: &'static str,
    pub color: &'static str,
    pub read: fn(&SensorReading) -> Option<f64>,
}

pub const METRICS: [Metric; 6] = [
    Metric {
        key: "temperature",
        title: "Suhu",
        unit: "°C",
        icon: "temp",
        color: "#f59b65",
        read: |s| Some(s.temperature),
    },
    Metric {
        key: "tds",
        title: "TDS",
        unit: "ppm",
        icon: "ph",
        color: "#b198f9",
        read: |s| s.tds,
    },
    Metric {
        key: "turbidity",
        title: "Turbidity",
        unit: "%",
        icon: "waves",
        color: "#f2c457",
        read: |s| s.turbidity,
    },
    Metric {
        key: "water_level",
        title: "Level Air",
        unit: "%",
        icon: "water",
        color: "#68bdf4",
        read: |s| Some(s.water_level),
    },
    Metric {
        key: "soil_moisture",
        title: "Soil Moisture",
        unit: "%",
        icon: "layers",
        color: "#6ed3a0",
        read: |s| s.soil_moisture,
    },
    Metric {
        key: "weight",
        title: "Berat",
        unit: "g",
        icon: "feeding",
        color: "#f38dac",
        read: |s| s.weight,
    },
];

#[component]
pub fn ThingSpeakPanel(#[prop(default = false)] with_analytics: bool) -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let historical = Signal::derive(move || {
        store.data_stale.get()
            || store.device.with(|d| {
                d.as_ref()
                    .is_none_or(|device| device.connection_status != "online")
            })
    });
    let period = RwSignal::new("recent".to_string());
    let tick = RwSignal::new(());
    if let Ok(timer) =
        set_interval_with_handle(move || tick.set(()), std::time::Duration::from_secs(5))
    {
        on_cleanup(move || timer.clear());
    }
    let live_end = Signal::derive(move || {
        (period.get() == "10m").then(|| {
            tick.track();
            Utc::now()
        })
    });
    let history = RwSignal::new(Vec::<SensorReading>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let request_id = RwSignal::new(0u64);
    // Only backfill on a period change or periodic reconciliation. Live events
    // are rendered independently, even while the history request is pending.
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
            let result = crate::api::fetch_sensor_history(&p).await;
            if request_id.try_get_untracked() != Some(id) {
                return;
            }
            loading.set(false);
            match result {
                Ok(res) => {
                    error.set(None);
                    history.set(res.readings);
                }
                Err(e) => error.set(Some(e)),
            }
        });
    });

    // One shared snapshot for the six graphs. A live event never waits for HTTP.
    let series =
        Memo::new(move |_| {
            let p = period.get();
            let mut rows = history.get();
            let newest = rows.last().map(|r| r.recorded_at);
            rows.extend(store.recent_sensors.get().into_iter().filter(|s| {
                p == "recent" || p == "10m" || newest.is_none_or(|t| s.recorded_at >= t)
            }));
            let rows = if p == "recent" {
                latest_chart_readings(rows)
            } else {
                let since = live_end.get().unwrap_or_else(Utc::now)
                    - chart_window(&p).expect("periode grafik");
                chart_readings(rows, since)
            };
            METRICS.map(|metric| {
                rows.iter()
                    .filter_map(|r| {
                        let value = (metric.read)(r)?;
                        Some(ChartPoint {
                            recorded_at: r.recorded_at,
                            label: match p.as_str() {
                                "recent" | "10m" => fmt_time_short(r.recorded_at),
                                _ => fmt_chart_label(r.recorded_at, &p),
                            },
                            timestamp: (r.recorded_at + Duration::hours(7))
                                .format("%d/%m %H:%M:%S WIB")
                                .to_string(),
                            value,
                        })
                    })
                    .collect::<Vec<_>>()
            })
        });
    view! {
        <div class="grid-sensors">
            {move || {
                let sample = store.latest_sensor.get().filter(|s| s.thingspeak_entry_id.is_some());
                let stale = historical.get();
                let settings = store.settings.get();
                METRICS.into_iter().enumerate().map(|(i, metric)| {
                    let value = sample.as_ref().and_then(metric.read);
                    let warning = settings.as_ref().zip(value).is_some_and(|(cfg, v)| match i {
                        0 => v < cfg.temp_min || v > cfg.temp_max,
                        3 => v < cfg.water_level_min || v > cfg.water_level_max,
                        _ => false,
                    });
                    let (variant, label) = if value.is_none() { ("neutral", "N/A") }
                        else if stale { ("neutral", "Terakhir") }
                        else if warning { ("warning", "Di luar batas") }
                        else { ("success", "Terbaca") };
                    view! {
                        <SensorCard icon=metric.icon title=metric.title unit=metric.unit
                            value_text=value.map(|v| format!("{v:.1}")).unwrap_or_else(|| "—".into())
                            subtitle=sample.as_ref().map(|s| (s.recorded_at + Duration::hours(7)).format("%d/%m %H:%M:%S WIB").to_string())
                                .unwrap_or_else(|| "Menunggu ESP32".into())
                            status_variant=variant status_label=label.to_string()
                            is_stale=stale && sample.is_some() />
                    }
                }).collect_view()
            }}
        </div>
        {with_analytics.then(|| view! { <PeakAnalytics /> })}
        <section class="col sensor-history" aria-label="Grafik sensor ThingSpeak">
            <div class="row-wrap" style="justify-content: space-between;">
                <h2 class="section-title">"Grafik sensor"</h2>
                <span class="text-xs muted" aria-live="polite">{move || {
                    let Some(sample) = store.latest_sensor.get() else { return "Menunggu ESP32".to_string() };
                    let status = if historical.get() { "Data terakhir" }
                        else if store.ws_connected.get() { "Live" } else { "Pembaruan HTTP" };
                    let time = (sample.recorded_at + Duration::hours(7)).format("%d/%m/%Y %H:%M:%S WIB").to_string();
                    format!("{status} · {time} · #{}", sample.id)
                }}</span>
            </div>
            <div class="row-wrap" role="group" aria-label="Rentang grafik">
                {[("recent","48 Terakhir"), ("10m","Live 10 Menit"), ("1h","1 Jam"), ("6h","6 Jam"), ("24h","24 Jam"), ("7d","7 Hari")].into_iter().map(|(p,label)| view! {
                    <button type="button"
                        aria-pressed=move || period.get() == p
                        class=move || if period.get() == p { "tab-btn active" } else { "tab-btn" }
                        on:click=move |_| {
                            if period.get_untracked() == p { return; }
                            history.set(Vec::new());
                            error.set(None);
                            loading.set(true);
                            period.set(p.to_string());
                        }>{label}</button>
                }).collect_view()}
            </div>
            {move || loading.get().then(|| view! { <span class="text-xs muted" role="status">"Memuat riwayat ThingSpeak…"</span> })}
            {move || error.get().map(|msg| view! {
                <div class="stale-banner">
                    <span>{msg}</span>
                    <button type="button" class="btn btn-sm" on:click=move |_| {
                        loading.set(true);
                        error.set(None);
                        refresh.update(|n| *n += 1);
                    }>"Coba lagi"</button>
                </div>
            })}
            <div class="sensor-plots">
                {METRICS.into_iter().enumerate().map(|(i,metric)| {
                    let points = Signal::derive(move || series.with(|all| all[i].clone()));
                    view! {
                        <GlassCard class="sensor-plot">
                            <div class="row-between">
                                <h3 class="section-title">
                                    <span class="plot-key" style:background=metric.color></span>
                                    {metric.title}
                                    <span class="text-xs muted">{metric.unit}</span>
                                </h3>
                                <span class="text-xs muted">{format!("Field {}",i+1)}</span>
                            </div>
                            <SvgLineChart points=points live_end=live_end title=metric.title
                                unit=Signal::derive(move || metric.unit.to_string())
                                color=Signal::derive(move || metric.color.to_string())
                                empty_message="Belum ada pembacaan sensor pada rentang ini." />
                        </GlassCard>
                    }
                }).collect_view()}
            </div>
        </section>
    }
}
