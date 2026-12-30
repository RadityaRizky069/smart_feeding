use crate::components::aquarium_visual::AquariumVisual;
use crate::components::aquascape_studio::{AquascapeStudioPanel, AquascapeStudioState};
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::thingspeak::ThingSpeakPanel;
use crate::state::AppStore;
use aquasense_shared::{AquascapeObject, FeedingRunState};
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

    view! {
        <div class="col page-transition" style="gap: 30px;">
            {move || store.data_stale.get().then(|| view! {
                <div class="stale-banner">
                    <span>"Belum ada pembacaan baru dari ESP32 dalam 60 detik terakhir."</span>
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

            <ThingSpeakPanel />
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

                <GlassCard>
                    <div class="col" style="gap: 20px;">
                        <h2 class="section-title">"ESP32 · ThingSpeak"</h2>
                        <div class="row-between row-wrap">
                            <span class="text-sm muted">{move || store.latest_sensor.get()
                                .map(|s| format!("Terakhir diperbarui {} WIB", crate::pages::fmt_time_short(s.recorded_at)))
                                .unwrap_or_else(|| "Menunggu pembacaan ESP32".into())}</span>
                            <A href="/devices" attr:class="btn btn-sm">"Detail perangkat"</A>
                        </div>
                    </div>
                </GlassCard>
            </section>
        </div>
    }
}
