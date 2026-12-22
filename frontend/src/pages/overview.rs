use crate::components::aquarium_visual::AquariumVisual;
use crate::components::aquascape_studio::{AquascapeStudioPanel, AquascapeStudioState};
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::state::AppStore;
use aquasense_shared::{AquascapeObject, FeedingRunState, WaterChangeState};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;

/// Overview V6 — Apple-inspired soft Liquid Glass centerpiece.
/// Unified breathable sensor shelf, calm numerical typography, and uncluttered 16:9 aquascape.
#[component]
pub fn OverviewPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let studio = AquascapeStudioState::new();

    // Ensure aquascape layout is loaded from backend
    Effect::new(move |_| {
        if !store.aquascape_loaded.get() {
            store.refresh_aquascape();
        }
    });

    let active_objects_json = Signal::derive(move || {
        if studio.edit_mode.get() {
            serde_json::to_string(&studio.draft_objects.get()).unwrap_or_else(|_| "[]".to_string())
        } else if store.aquascape_loaded.get() {
            serde_json::to_string(&store.aquascape_objects.get()).unwrap_or_default()
        } else {
            String::new()
        }
    });

    let on_aq_select = Callback::new(move |id: Option<String>| {
        studio.selected_id.set(id);
    });

    let on_aq_commit = Callback::new(move |(objs, sel): (Vec<AquascapeObject>, Option<String>)| {
        studio.commit_mutation(objs);
        studio.selected_id.set(sel);
    });

    let on_aq_drop_new = Callback::new(move |(obj_type, x, y): (String, f64, f64)| {
        studio.add_object(&obj_type, Some((x, y)));
    });

    let on_aq_invalid_drop = Callback::new(move |_: ()| {
        store.push_toast(
            "warning",
            "Area Tidak Valid",
            "Letakkan dekorasi di bawah permukaan air akuarium.",
        );
    });

    // Track real sensor value changes to trigger gentle numerical transitions only on actual updates
    let temp_rev = RwSignal::new(0u64);
    let ph_rev = RwSignal::new(0u64);
    let wl_rev = RwSignal::new(0u64);
    let prev_vals = RwSignal::new((0.0_f64, 0.0_f64, 0.0_f64));

    Effect::new(move |_| {
        if let Some(s) = store.latest_sensor.get() {
            let (pt, pp, pw) = prev_vals.get_untracked();
            if (s.temperature - pt).abs() > 0.04 {
                temp_rev.update(|n| *n += 1);
            }
            if (s.ph - pp).abs() > 0.009 {
                ph_rev.update(|n| *n += 1);
            }
            if (s.water_level - pw).abs() > 0.04 {
                wl_rev.update(|n| *n += 1);
            }
            prev_vals.set((s.temperature, s.ph, s.water_level));
        }
    });

    let water_level_sig = Signal::derive(move || {
        // Tanpa data sensor, jangan tampilkan angka level palsu.
        store
            .latest_sensor
            .get()
            .map(|s| s.water_level)
            .unwrap_or(0.0)
    });

    let feeding_active_sig = Signal::derive(move || {
        store
            .feeding
            .get()
            .map(|f| f.run_state == FeedingRunState::Feeding)
            .unwrap_or(false)
    });

    let on_toggle_feeding = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        let next = !store
            .feeding
            .get_untracked()
            .map(|f| f.auto_enabled)
            .unwrap_or(false);
        spawn_local(async move {
            match crate::api::toggle_auto_feeding(&token, next).await {
                Ok(st) => {
                    store.feeding.set(Some(st));
                    store.push_toast(
                        "success",
                        "Automatic Feeding",
                        if next {
                            "Diaktifkan."
                        } else {
                            "Dinonaktifkan."
                        },
                    );
                }
                Err(e) => store.push_toast("danger", "Gagal Mengubah Status", e),
            }
        });
    };

    let on_toggle_water = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        let next = !store
            .water_change
            .get_untracked()
            .map(|w| w.auto_enabled)
            .unwrap_or(false);
        spawn_local(async move {
            match crate::api::toggle_auto_water_change(&token, next).await {
                Ok(wc) => {
                    store.water_change.set(Some(wc));
                    store.push_toast(
                        "success",
                        "Automatic Water Change",
                        if next {
                            "Diaktifkan."
                        } else {
                            "Dinonaktifkan."
                        },
                    );
                }
                Err(e) => store.push_toast("danger", "Gagal Mengubah Status", e),
            }
        });
    };

    view! {
        <div class="col page-transition" style="gap: 30px;">
            {move || store.data_stale.get().then(|| view! {
                <div class="stale-banner">
                    <span>"Data sensor sedang menunggu pembaruan WebSocket."</span>
                    <button class="btn btn-sm" type="button" on:click=move |_| store.refresh_dashboard()>
                        "Muat Ulang"
                    </button>
                </div>
            })}

            <div class="page-header hero-enter">
                <h1 class="page-title">
                    {move || store.settings.get().map(|s| s.aquarium_name).unwrap_or_else(|| "AquaSense Reef Studio".to_string())}
                </h1>
                {move || if !studio.edit_mode.get() {
                    view! {
                        <button
                            type="button"
                            class="btn btn-sm edit-aquarium-btn"
                            on:click=move |_| studio.enter(store)
                        >
                            <Icon name="edit" size=15 />
                            <span>"Edit Aquarium"</span>
                        </button>
                    }.into_any()
                } else {
                    view! {
                        <span class="studio-mode-badge">
                            <span class="pulse-dot"></span>
                            "Aquascape Studio"
                        </span>
                    }.into_any()
                }}
            </div>

            // 1. Focal Centerpiece: Wide 16:9 Immersive Tropical Aquascape + Aquascape Studio
            <section class="aquarium-showcase hero-enter" aria-label="Visualisasi Akuarium">
                <AquariumVisual
                    water_level=water_level_sig
                    feeding_active=feeding_active_sig
                    objects_json=active_objects_json
                    edit_mode=Signal::derive(move || studio.edit_mode.get())
                    selected_id=Signal::derive(move || studio.selected_id.get())
                    on_select=on_aq_select
                    on_commit=on_aq_commit
                    on_drop_new=on_aq_drop_new
                    on_invalid_drop=on_aq_invalid_drop
                />
                {move || studio.edit_mode.get().then(|| view! {
                    <AquascapeStudioPanel studio=studio />
                })}
            </section>

            // 2. Unified Breathable Liquid Glass Sensor Shelf (Temperature, pH, Water Level)
            <section class="metric-shelf" aria-label="Kondisi Air Utama">
                {move || {
                    let s = store.latest_sensor.get();
                    let cfg = store.settings.get();
                    let stale = store.data_stale.get();

                    let temp = s.as_ref().map(|x| x.temperature);
                    let t_min = cfg.as_ref().map(|c| c.temp_min).unwrap_or(25.0);
                    let t_max = cfg.as_ref().map(|c| c.temp_max).unwrap_or(29.0);
                    let (t_cls, t_lbl) = match temp {
                        None => ("status-inline neutral", "Menunggu Data"),
                        Some(t) if t < t_min || t > t_max => {
                            ("status-inline warning", "Di Luar Batas")
                        }
                        Some(_) => ("status-inline success", "Normal"),
                    };

                    let ph = s.as_ref().map(|x| x.ph);
                    let ph_min = cfg.as_ref().map(|c| c.ph_min).unwrap_or(6.5);
                    let ph_max = cfg.as_ref().map(|c| c.ph_max).unwrap_or(7.8);
                    let (p_cls, p_lbl) = match ph {
                        None => ("status-inline neutral", "Menunggu Data"),
                        Some(v) if v < ph_min || v > ph_max => {
                            ("status-inline warning", "Peringatan")
                        }
                        Some(_) => ("status-inline success", "Stabil"),
                    };

                    let wl = s.as_ref().map(|x| x.water_level);
                    let wl_min = cfg.as_ref().map(|c| c.water_level_min).unwrap_or(70.0);
                    let wl_max = cfg.as_ref().map(|c| c.water_level_max).unwrap_or(95.0);
                    let (w_cls, w_lbl) = match wl {
                        None => ("status-inline neutral", "Menunggu Data"),
                        Some(v) if v < wl_min => ("status-inline warning", "Rendah"),
                        Some(v) if v > wl_max => ("status-inline danger", "Tinggi"),
                        Some(_) => ("status-inline success", "Optimal"),
                    };

                    let opacity_style = if stale { "opacity: 0.55;" } else { "" };
                    let t_key = temp_rev.get();
                    let p_key = ph_rev.get();
                    let w_key = wl_rev.get();

                    view! {
                        <div class="metric-cell">
                            <div class="row-between">
                                <span class="metric-label">"Temperature"</span>
                                <span class=t_cls>
                                    <span class="pulse-dot"></span>
                                    {t_lbl}
                                </span>
                            </div>
                            <div class="metric-reading value-tick" data-rev=t_key style=opacity_style>
                                {temp.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "--".to_string())}
                                <span class="metric-unit">"°C"</span>
                            </div>
                        </div>

                        <div class="metric-cell">
                            <div class="row-between">
                                <span class="metric-label">"pH"</span>
                                <span class=p_cls>
                                    <span class="pulse-dot"></span>
                                    {p_lbl}
                                </span>
                            </div>
                            <div class="metric-reading value-tick" data-rev=p_key style=opacity_style>
                                {ph.map(|v| format!("{:.2}", v)).unwrap_or_else(|| "--".to_string())}
                            </div>
                        </div>

                        <div class="metric-cell">
                            <div class="row-between">
                                <span class="metric-label">"Water Level"</span>
                                <span class=w_cls>
                                    <span class="pulse-dot"></span>
                                    {w_lbl}
                                </span>
                            </div>
                            <div class="metric-reading value-tick" data-rev=w_key style=opacity_style>
                                {wl.map(|v| format!("{:.1}", v)).unwrap_or_else(|| "--".to_string())}
                                <span class="metric-unit">"%"</span>
                            </div>
                        </div>
                    }
                }}
            </section>

            // 3. Two Soft Layered Automation Panels
            <section class="grid-2" aria-label="Otomatisasi Akuarium">
                <GlassCard interactive=true>
                    {move || {
                        let f = store.feeding.get();
                        let auto_on = f.as_ref().map(|x| x.auto_enabled).unwrap_or(false);
                        let next_txt = f
                            .as_ref()
                            .and_then(|x| x.next_schedule.as_ref())
                            .map(|s| format!("Jadwal berikutnya {}", s.time_hhmm))
                            .unwrap_or_else(|| "Belum ada jadwal aktif".to_string());
                        view! {
                            <div class="col" style="gap: 20px;">
                                <div class="row-between">
                                    <h2 class="section-title">"Automatic Feeding"</h2>
                                    <button
                                        type="button"
                                        class=if auto_on { "switch active" } else { "switch" }
                                        aria-label="Aktifkan atau nonaktifkan Automatic Feeding"
                                        on:click=on_toggle_feeding
                                    >
                                        <span class="switch-knob"></span>
                                    </button>
                                </div>
                                <div class="row-between row-wrap">
                                    <span class="text-sm muted">{next_txt}</span>
                                    <A href="/feeding" attr:class="btn btn-primary btn-sm">"Atur Feeding"</A>
                                </div>
                            </div>
                        }
                    }}
                </GlassCard>

                <GlassCard interactive=true>
                    {move || {
                        let w = store.water_change.get();
                        let auto_on = w.as_ref().map(|x| x.auto_enabled).unwrap_or(false);
                        let active = w.as_ref().map(|x| x.state.is_active()).unwrap_or(false);
                        let subtitle = if active {
                            let st = w.as_ref().map(|x| x.state).unwrap_or(WaterChangeState::Idle);
                            let prog = w.as_ref().map(|x| x.progress_percent).unwrap_or(0.0);
                            format!("{} ({:.0}%)", st.label_id(), prog)
                        } else {
                            w.as_ref()
                                .and_then(|x| x.next_schedule.as_ref())
                                .map(|s| format!("Jadwal berikutnya {} ({:.0}%)", s.time_hhmm, s.target_change_percent))
                                .unwrap_or_else(|| "Belum ada jadwal aktif".to_string())
                        };
                        view! {
                            <div class="col" style="gap: 20px;">
                                <div class="row-between">
                                    <h2 class="section-title">"Automatic Water Change"</h2>
                                    <button
                                        type="button"
                                        class=if auto_on { "switch active" } else { "switch" }
                                        aria-label="Aktifkan atau nonaktifkan Automatic Water Change"
                                        on:click=on_toggle_water
                                    >
                                        <span class="switch-knob"></span>
                                    </button>
                                </div>
                                <div class="row-between row-wrap">
                                    <span class="text-sm muted">{subtitle}</span>
                                    <A href="/water-management" attr:class="btn btn-primary btn-sm">"Atur Air"</A>
                                </div>
                            </div>
                        }
                    }}
                </GlassCard>
            </section>
        </div>
    }
}
