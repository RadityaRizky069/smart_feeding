use crate::components::chart::{ChartPoint, SvgLineChart};
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::sensor_card::SensorCard;
use crate::pages::{fmt_chart_label, fmt_datetime, fmt_time_short};
use crate::state::AppStore;
use aquasense_shared::{DeviceMode, SensorReading};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn MonitoringPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let period = RwSignal::new("24h".to_string());
    let history = RwSignal::new(Vec::<SensorReading>::new());
    let loading = RwSignal::new(true);
    let resetting = RwSignal::new(false);

    let load_hist = move |p: String| {
        loading.set(true);
        spawn_local(async move {
            if let Ok(res) = crate::api::fetch_sensor_history(&p).await {
                history.set(res.readings);
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        load_hist(period.get());
    });

    let on_reset_sim = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        if resetting.get_untracked() {
            return;
        }
        resetting.set(true);
        spawn_local(async move {
            match crate::api::reset_simulator(&token).await {
                Ok(res) => {
                    store.push_toast("success", "Simulasi Direset", res.message);
                    store.refresh_dashboard();
                    load_hist(period.get_untracked());
                }
                Err(e) => store.push_toast("danger", "Gagal Reset Simulasi", e),
            }
            resetting.set(false);
        });
    };

    let temp_pts = Signal::derive(move || {
        let p = period.get();
        history
            .get()
            .into_iter()
            .map(|r| ChartPoint {
                label: fmt_chart_label(r.recorded_at, &p),
                value: r.temperature,
                timestamp: fmt_datetime(r.recorded_at),
            })
            .collect::<Vec<_>>()
    });

    let ph_pts = Signal::derive(move || {
        let p = period.get();
        history
            .get()
            .into_iter()
            .map(|r| ChartPoint {
                label: fmt_chart_label(r.recorded_at, &p),
                value: r.ph,
                timestamp: fmt_datetime(r.recorded_at),
            })
            .collect::<Vec<_>>()
    });

    let wl_pts = Signal::derive(move || {
        let p = period.get();
        history
            .get()
            .into_iter()
            .map(|r| ChartPoint {
                label: fmt_chart_label(r.recorded_at, &p),
                value: r.water_level,
                timestamp: fmt_datetime(r.recorded_at),
            })
            .collect::<Vec<_>>()
    });

    view! {
        <div class="col page-transition" style="gap: 24px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Monitoring"</h1>
                    <p class="page-subtitle">
                        "Pembacaan seluruh sensor air dan tren historis perangkat."
                    </p>
                </div>
                <div class="row-wrap">
                    <div class="tabs">
                        {["1h", "6h", "24h", "7d"].into_iter().map(|p| {
                            let lbl = match p {
                                "1h" => "1 Jam",
                                "6h" => "6 Jam",
                                "24h" => "24 Jam",
                                _ => "7 Hari",
                            };
                            view! {
                                <button
                                    type="button"
                                    class=move || if period.get() == p { "tab-btn active" } else { "tab-btn" }
                                    on:click=move |_| period.set(p.to_string())
                                >{lbl}</button>
                            }
                        }).collect_view()}
                    </div>
                    {move || {
                        let is_sim = store.device.get().map(|d| d.mode == DeviceMode::Simulation).unwrap_or(true);
                        is_sim.then(|| view! {
                            <button
                                class="btn btn-sm"
                                type="button"
                                disabled=move || resetting.get()
                                on:click=on_reset_sim
                            >
                                <Icon name="refresh" size=15 />
                                {move || if resetting.get() { "Mereset..." } else { "Reset Simulasi" }}
                            </button>
                        })
                    }}
                </div>
            </div>

            // Complete 6-sensor telemetry matrix (primary + secondary sensors)
            <div class="grid-sensors">
                {move || {
                    let s = store.latest_sensor.get();
                    let cfg = store.settings.get();
                    let dev = store.device.get();
                    let stale = store.data_stale.get();

                    let temp = s.as_ref().map(|x| x.temperature).unwrap_or(27.3);
                    let t_min = cfg.as_ref().map(|c| c.temp_min).unwrap_or(25.0);
                    let t_max = cfg.as_ref().map(|c| c.temp_max).unwrap_or(29.0);
                    let (t_var, t_lbl) = if temp < t_min || temp > t_max { ("warning", "Di Luar Batas") } else { ("success", "Normal") };

                    let ph = s.as_ref().map(|x| x.ph).unwrap_or(7.18);
                    let ph_min = cfg.as_ref().map(|c| c.ph_min).unwrap_or(6.5);
                    let ph_max = cfg.as_ref().map(|c| c.ph_max).unwrap_or(7.8);
                    let (p_var, p_lbl) = if ph < ph_min || ph > ph_max { ("warning", "Peringatan") } else { ("success", "Stabil") };

                    let wl = s.as_ref().map(|x| x.water_level).unwrap_or(86.5);
                    let wl_min = cfg.as_ref().map(|c| c.water_level_min).unwrap_or(70.0);
                    let wl_max = cfg.as_ref().map(|c| c.water_level_max).unwrap_or(95.0);
                    let (w_var, w_lbl) = if wl < wl_min { ("warning", "Rendah") } else if wl > wl_max { ("danger", "Tinggi") } else { ("success", "Optimal") };

                    let has_turb = dev.as_ref().map(|d| d.has_turbidity_sensor).unwrap_or(true);
                    let turb = s.as_ref().and_then(|x| x.turbidity);
                    let (tu_val, tu_var, tu_lbl) = if !has_turb || turb.is_none() {
                        ("N/A".to_string(), "neutral", "Tidak Tersedia")
                    } else {
                        let v = turb.unwrap_or(11.0);
                        let (vv, ll) = if v > 20.0 { ("warning", "Keruh") } else { ("success", "Jernih") };
                        (format!("{:.1}", v), vv, ll)
                    };

                    let has_do = dev.as_ref().map(|d| d.has_do_sensor).unwrap_or(true);
                    let do_v = s.as_ref().and_then(|x| x.dissolved_oxygen);
                    let (do_txt, do_var, do_lbl) = if !has_do || do_v.is_none() {
                        ("N/A".to_string(), "neutral", "Tidak Didukung")
                    } else {
                        let v = do_v.unwrap_or(7.5);
                        let (vv, ll) = if v < 5.0 { ("warning", "Rendah") } else { ("success", "Baik") };
                        (format!("{:.2}", v), vv, ll)
                    };

                    let leak = s.as_ref().map(|x| x.leak_detected).unwrap_or(false);
                    let last_seen = dev.as_ref().map(|d| fmt_time_short(d.last_seen)).unwrap_or_else(|| "-".to_string());

                    view! {
                        <SensorCard
                            icon="temp"
                            title="Temperature"
                            value_text=format!("{:.1}", temp)
                            unit="°C"
                            status_variant=t_var
                            status_label=t_lbl.to_string()
                            subtitle=format!("Batas {:.1} – {:.1} °C", t_min, t_max)
                            is_stale=stale
                        />
                        <SensorCard
                            icon="ph"
                            title="pH Level"
                            value_text=format!("{:.2}", ph)
                            unit="pH"
                            status_variant=p_var
                            status_label=p_lbl.to_string()
                            subtitle=format!("Rentang {:.1} – {:.1}", ph_min, ph_max)
                            is_stale=stale
                        />
                        <SensorCard
                            icon="water"
                            title="Water Level"
                            value_text=format!("{:.1}", wl)
                            unit="%"
                            status_variant=w_var
                            status_label=w_lbl.to_string()
                            subtitle=format!("Ambang {:.0}% – {:.0}%", wl_min, wl_max)
                            is_stale=stale
                        />
                        <SensorCard
                            icon="waves"
                            title="Water Turbidity"
                            value_text=tu_val
                            unit="NTU"
                            status_variant=tu_var
                            status_label=tu_lbl.to_string()
                            subtitle="Kekeruhan air".to_string()
                            is_stale=stale
                        />
                        <SensorCard
                            icon="oxygen"
                            title="Dissolved Oxygen"
                            value_text=do_txt
                            unit="mg/L"
                            status_variant=do_var
                            status_label=do_lbl.to_string()
                            subtitle="Oksigen terlarut".to_string()
                            is_stale=stale
                        />
                        <SensorCard
                            icon="shield"
                            title="Deteksi Kebocoran"
                            value_text=if leak { "Bocor".to_string() } else { "Aman".to_string() }
                            unit=""
                            status_variant=if leak { "danger" } else { "success" }
                            status_label=if leak { "Kritis".to_string() } else { "Normal".to_string() }
                            subtitle=format!("Pembaruan {}", last_seen)
                            is_stale=stale
                        />
                    }
                }}
            </div>

            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h2 class="section-title">"Riwayat Suhu Air (°C)"</h2>
                    {move || if loading.get() {
                        view! { <div class="skeleton" style="height: 220px;"></div> }.into_any()
                    } else {
                        view! {
                            <SvgLineChart
                                points=temp_pts
                                unit=Signal::derive(|| "°C".to_string())
                                color=Signal::derive(|| "rgba(255, 255, 255, 0.90)".to_string())
                                empty_message="Data riwayat suhu belum tersedia."
                            />
                        }.into_any()
                    }}
                </div>
            </GlassCard>

            <div class="grid-2">
                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <h2 class="section-title">"Riwayat pH"</h2>
                        <SvgLineChart
                            points=ph_pts
                            unit=Signal::derive(|| "pH".to_string())
                            color=Signal::derive(|| "rgba(220, 224, 226, 0.90)".to_string())
                            empty_message="Data riwayat pH belum tersedia."
                        />
                    </div>
                </GlassCard>

                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <h2 class="section-title">"Riwayat Ketinggian Air (%)"</h2>
                        <SvgLineChart
                            points=wl_pts
                            unit=Signal::derive(|| "%".to_string())
                            color=Signal::derive(|| "rgba(235, 238, 240, 0.90)".to_string())
                            empty_message="Data riwayat ketinggian air belum tersedia."
                        />
                    </div>
                </GlassCard>
            </div>
        </div>
    }
}
