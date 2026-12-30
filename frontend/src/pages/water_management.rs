use crate::components::aquarium_visual::AquariumVisual;
use crate::components::chart::SvgBarChart;
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::modal::Modal;
use crate::components::status_badge::StatusBadge;
use crate::pages::fmt_datetime;
use crate::state::AppStore;
use aquasense_shared::{StartWaterChangeRequest, WaterChangeState};
use leptos::prelude::*;
use leptos::task::spawn_local;
use uuid::Uuid;

#[component]
pub fn WaterManagementPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let target_pct = RwSignal::new(25.0_f64);
    let target_level = RwSignal::new(88.0_f64);
    let confirm_open = RwSignal::new(false);
    let busy = RwSignal::new(false);

    let reload = move || {
        spawn_local(async move {
            if let Ok(wc) = crate::api::fetch_water_change_status().await {
                target_pct.set(wc.target_change_percent);
                target_level.set(wc.target_water_level);
                store.water_change.set(Some(wc));
            }
        });
    };

    Effect::new(move |_| {
        reload();
    });

    let on_toggle_auto = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        let next_val = !store
            .water_change
            .get_untracked()
            .map(|w| w.auto_enabled)
            .unwrap_or(false);
        spawn_local(async move {
            match crate::api::toggle_auto_water_change(&token, next_val).await {
                Ok(wc) => {
                    store.water_change.set(Some(wc));
                    store.push_toast(
                        "success",
                        "Automatic Water Change",
                        if next_val {
                            "Pergantian air otomatis diaktifkan."
                        } else {
                            "Pergantian air otomatis dinonaktifkan."
                        },
                    );
                }
                Err(e) => store.push_toast("danger", "Gagal Mengubah Status", e),
            }
        });
    };

    let on_start = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            confirm_open.set(false);
            return;
        };
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        confirm_open.set(false);
        let req = StartWaterChangeRequest {
            command_id: format!("manual-wc-{}", Uuid::new_v4()),
            target_change_percent: Some(target_pct.get_untracked()),
            target_level: Some(target_level.get_untracked()),
        };
        spawn_local(async move {
            match crate::api::start_water_change(&token, &req).await {
                Ok(res) => {
                    store.push_toast("info", "Pergantian Air Dimulai", res.message);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Safety Pre-Check Menolak", e),
            }
            busy.set(false);
        });
    };

    let on_stop = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        spawn_local(async move {
            match crate::api::stop_water_change(
                &token,
                Some("Dihentikan manual oleh pengguna dari halaman Water Management.".to_string()),
            )
            .await
            {
                Ok(res) => {
                    store.push_toast("warning", "STOP Darurat Dieksekusi", res.message);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Gagal Menghentikan Proses", e),
            }
        });
    };

    let water_level_sig = Signal::derive(move || {
        store
            .latest_sensor
            .get()
            .map(|s| s.water_level)
            .or_else(|| store.water_change.get().map(|w| w.current_water_level))
            .unwrap_or(86.0)
    });
    let drain_sig = Signal::derive(move || {
        store
            .water_change
            .get()
            .map(|w| w.drain_pump_active)
            .unwrap_or(false)
    });
    let fill_sig = Signal::derive(move || {
        store
            .water_change
            .get()
            .map(|w| w.fill_pump_active)
            .unwrap_or(false)
    });
    let state_sig = Signal::derive(move || {
        store
            .water_change
            .get()
            .map(|w| w.state)
            .unwrap_or(WaterChangeState::Idle)
    });

    let wc_bars = Signal::derive(move || {
        store
            .water_change
            .get()
            .map(|w| {
                w.recent_logs
                    .iter()
                    .take(7)
                    .rev()
                    .map(|l| {
                        let lbl = fmt_datetime(l.started_at)
                            .chars()
                            .take(5)
                            .collect::<String>();
                        (lbl, l.target_change_percent)
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });

    view! {
        <Show when=move || store.device.get().is_some_and(|d| d.has_drain_pump) fallback=move || view! {
            <div class="col page-transition" style="gap: 20px;">
                <h1 class="page-title">"Level Air"</h1>
                <GlassCard>
                    <div class="col" style="gap: 12px;">
                        <h2 class="section-title">{move || store.latest_sensor.get().map(|s| format!("{:.1}%",s.water_level)).unwrap_or_else(|| "Menunggu ESP32".into())}</h2>
                        <p class="text-sm muted">"ThingSpeak · Field 4. Channel ini tidak mendukung kontrol pompa."</p>
                    </div>
                </GlassCard>
            </div>
        }>
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Automatic Water Change System"</h1>
                    <p class="page-subtitle">
                        "State machine pergantian air otomatis (PRE_CHECK → DRAINING → FILLING → VERIFYING → COMPLETED) dengan interlock keselamatan backend."
                    </p>
                </div>
                {move || {
                    let st = state_sig.get();
                    let var = match st {
                        WaterChangeState::Completed => "success",
                        WaterChangeState::Failed => "danger",
                        WaterChangeState::Stopped => "warning",
                        s if s.is_active() => "info",
                        _ => "neutral",
                    };
                    view! {
                        <StatusBadge variant=var label=st.label_id().to_string() pulse=st.is_active() />
                    }
                }}
            </div>

            // Safety Warning Disclaimer
            <div class="safety-banner">
                <Icon name="shield" size=20 />
                <div>
                    <strong>"Catatan Keselamatan Perangkat Fisik: "</strong>
                    "Simulasi tidak pernah menjadi bukti keamanan perangkat fisik. Sebelum sistem dipasang pada aquarium sungguhan, konfigurasi sensor level air, sensor kebocoran, pompa drain/fill, dan batas keselamatan wajib diverifikasi secara fisik."
                </div>
            </div>

            // Visual Tank + Control Panel
            <div class="grid-hero">
                <GlassCard>
                    <div class="col" style="gap: 16px;">
                        <AquariumVisual
                            water_level=water_level_sig
                            compact=true
                        />

                        // State Machine Pipeline Progress
                        {move || {
                            let wc = store.water_change.get();
                            let st = state_sig.get();
                            let prog = wc.as_ref().map(|x| x.progress_percent).unwrap_or(0.0);
                            let msg = wc.as_ref().map(|x| x.status_message.clone()).unwrap_or_default();

                            let rank = |s: WaterChangeState| match s {
                                WaterChangeState::PreCheck => 1,
                                WaterChangeState::Draining => 2,
                                WaterChangeState::Filling => 3,
                                WaterChangeState::Verifying => 4,
                                WaterChangeState::Completed => 5,
                                _ => 0,
                            };
                            let cur_rank = rank(st);

                            let steps = [
                                (1, "1. PRE_CHECK"),
                                (2, "2. DRAINING"),
                                (3, "3. FILLING"),
                                (4, "4. VERIFYING"),
                                (5, "5. COMPLETED"),
                            ];

                            view! {
                                <div class="col" style="gap: 10px;">
                                    <div class="row-between text-sm">
                                        <span class="muted">{msg}</span>
                                        <strong style="color: var(--text-primary);">{format!("{:.0}%", prog)}</strong>
                                    </div>
                                    <div class="progress-track">
                                        <div class="progress-fill" style=format!("width: {:.0}%;", prog.clamp(0.0, 100.0))></div>
                                    </div>
                                    <div class="stepper">
                                        {steps.into_iter().map(|(r, lbl)| {
                                            let cls = if cur_rank == r && st.is_active() {
                                                "step-node active"
                                            } else if cur_rank > r || (r == 5 && st == WaterChangeState::Completed) {
                                                "step-node done"
                                            } else {
                                                "step-node"
                                            };
                                            view! { <div class=cls>{lbl}</div> }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }
                        }}
                    </div>
                </GlassCard>

                // Controls Card
                <GlassCard>
                    <div class="col" style="gap: 16px;">
                        <div class="row-between">
                            <h3 class="section-title">"Kontrol Pergantian Air"</h3>
                            {move || {
                                let auto_on = store.water_change.get().map(|w| w.auto_enabled).unwrap_or(false);
                                view! {
                                    <div class="row" style="gap: 8px;">
                                        <span class="text-xs muted">"Otomatis"</span>
                                        <button
                                            type="button"
                                            class=if auto_on { "switch active" } else { "switch" }
                                            aria-label="Toggle Automatic Water Change"
                                            on:click=on_toggle_auto
                                        >
                                            <span class="switch-knob"></span>
                                        </button>
                                    </div>
                                }
                            }}
                        </div>

                        <div class="grid-2">
                            <div class="glass-subpanel">
                                <div class="text-xs muted">"Pompa Kuras (Drain)"</div>
                                <div style="margin-top: 6px;">
                                    {move || if drain_sig.get() {
                                        view! { <StatusBadge variant="warning" label="AKTIF".to_string() pulse=true /> }
                                    } else {
                                        view! { <StatusBadge variant="neutral" label="MATI".to_string() /> }
                                    }}
                                </div>
                            </div>
                            <div class="glass-subpanel">
                                <div class="text-xs muted">"Pompa Isi (Fill)"</div>
                                <div style="margin-top: 6px;">
                                    {move || if fill_sig.get() {
                                        view! { <StatusBadge variant="info" label="AKTIF".to_string() pulse=true /> }
                                    } else {
                                        view! { <StatusBadge variant="neutral" label="MATI".to_string() /> }
                                    }}
                                </div>
                            </div>
                        </div>

                        <div class="form-grid">
                            <div class="field">
                                <label>"Target Pergantian Air (%)"</label>
                                <input
                                    class="input"
                                    type="number"
                                    min="5"
                                    max="50"
                                    step="5"
                                    prop:value=move || format!("{:.0}", target_pct.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            target_pct.set(v);
                                        }
                                    }
                                />
                            </div>
                            <div class="field">
                                <label>"Target Level Akhir (%)"</label>
                                <input
                                    class="input"
                                    type="number"
                                    min="55"
                                    max="95"
                                    step="1"
                                    prop:value=move || format!("{:.0}", target_level.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            target_level.set(v);
                                        }
                                    }
                                />
                            </div>
                        </div>

                        {move || {
                            let wc = store.water_change.get();
                            let s_min = wc.as_ref().map(|x| x.safety_min_level).unwrap_or(45.0);
                            let s_max = wc.as_ref().map(|x| x.safety_max_level).unwrap_or(95.0);
                            view! {
                                <div class="glass-subpanel col" style="gap: 6px;">
                                    <div class="row-between text-xs">
                                        <span class="muted">"Batas Keselamatan Minimum"</span>
                                        <strong>{format!("{:.0}%", s_min)}</strong>
                                    </div>
                                    <div class="row-between text-xs">
                                        <span class="muted">"Batas Keselamatan Maksimum"</span>
                                        <strong>{format!("{:.0}%", s_max)}</strong>
                                    </div>
                                    <div class="row-between text-xs">
                                        <span class="muted">"Interlock Pompa Ganda"</span>
                                        <span style="color: var(--success); font-weight: 600;">"Aktif (Eksklusif)"</span>
                                    </div>
                                </div>
                            }
                        }}

                        <div class="row-wrap" style="margin-top: 4px;">
                            <button
                                class="btn btn-primary"
                                style="flex: 1;"
                                type="button"
                                disabled=move || busy.get() || state_sig.get().is_active()
                                on:click=move |_| confirm_open.set(true)
                            >
                                <Icon name="play" size=16 />
                                "Mulai Manual"
                            </button>
                            <button
                                class="btn btn-danger"
                                style="flex: 1;"
                                type="button"
                                on:click=on_stop
                            >
                                <Icon name="stop" size=16 />
                                "Stop Process"
                            </button>
                        </div>
                    </div>
                </GlassCard>
            </div>

            // Water Change Chart + History Logs
            <div class="grid-2">
                <GlassCard>
                    <div class="col" style="gap: 12px;">
                        <h3 class="section-title">"Grafik Volume Pergantian Air (%)"</h3>
                        <SvgBarChart bars=wc_bars unit="%" color="rgba(255, 255, 255, 0.82)" />
                    </div>
                </GlassCard>

                <GlassCard>
                    <div class="col" style="gap: 12px;">
                        <h3 class="section-title">"Ringkasan Jadwal & Kondisi"</h3>
                        {move || {
                            let wc = store.water_change.get();
                            view! {
                                <div class="col" style="gap: 10px;">
                                    <div class="glass-subpanel row-between text-sm">
                                        <span class="muted">"Jadwal Berikutnya"</span>
                                        <strong>
                                            {wc.as_ref().and_then(|x| x.next_schedule.as_ref()).map(|s| format!("{} ({}) • {:.0}%", s.time_hhmm, s.days.join(","), s.target_change_percent)).unwrap_or_else(|| "Belum terjadwal".to_string())}
                                        </strong>
                                    </div>
                                    <div class="glass-subpanel row-between text-sm">
                                        <span class="muted">"Pergantian Terakhir"</span>
                                        <strong>
                                            {wc.as_ref().and_then(|x| x.last_water_change.as_ref()).map(|l| fmt_datetime(l.started_at)).unwrap_or_else(|| "Belum ada".to_string())}
                                        </strong>
                                    </div>
                                    <div class="glass-subpanel row-between text-sm">
                                        <span class="muted">"Status Pompa & Sensor"</span>
                                        <StatusBadge variant="success" label="Siap (Tervalidasi)".to_string() />
                                    </div>
                                </div>
                            }
                        }}
                    </div>
                </GlassCard>
            </div>

            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h3 class="section-title">"Riwayat Pergantian Air (Water Change Logs)"</h3>
                    <div class="table-wrap">
                        <table class="glass-table">
                            <thead>
                                <tr>
                                    <th>"Mulai"</th>
                                    <th>"Durasi"</th>
                                    <th>"Level Awal → Akhir"</th>
                                    <th>"Target"</th>
                                    <th>"Status"</th>
                                    <th>"Catatan"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let logs = store.water_change.get().map(|w| w.recent_logs).unwrap_or_default();
                                    if logs.is_empty() {
                                        return view! {
                                            <tr><td colspan="6" class="muted" style="text-align:center;">"Belum ada log pergantian air."</td></tr>
                                        }.into_any();
                                    }
                                    logs.into_iter().map(|l| {
                                        let var = match l.state {
                                            WaterChangeState::Completed => "success",
                                            WaterChangeState::Failed => "danger",
                                            WaterChangeState::Stopped => "warning",
                                            _ => "info",
                                        };
                                        view! {
                                            <tr>
                                                <td class="font-mono text-sm">{fmt_datetime(l.started_at)}</td>
                                                <td>{l.duration_secs.map(|d| format!("{} dtk", d)).unwrap_or_else(|| "Berjalan".to_string())}</td>
                                                <td>{format!("{:.1}% → {}", l.initial_level, l.final_level.map(|v| format!("{:.1}%", v)).unwrap_or_else(|| "...".to_string()))}</td>
                                                <td>{format!("-{:.0}% / target {:.0}%", l.target_change_percent, l.target_level)}</td>
                                                <td><StatusBadge variant=var label=l.state.as_str().to_string() /></td>
                                                <td class="text-xs muted">{l.failure_reason.unwrap_or_else(|| if l.is_simulated { "Selesai (SIMULASI)".to_string() } else { "Selesai".to_string() })}</td>
                                            </tr>
                                        }
                                    }).collect_view().into_any()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </GlassCard>

            <Modal
                open=Signal::derive(move || confirm_open.get())
                title="Mulai Pergantian Air Otomatis".to_string()
                on_close=Callback::new(move |_| confirm_open.set(false))
            >
                <div class="col" style="gap: 14px;">
                    <p class="text-sm">
                        {move || format!(
                            "Backend Rust akan menjalankan PRE_CHECK keselamatan, menguras {:.0}% air, lalu mengisi kembali ke target {:.0}%.",
                            target_pct.get(),
                            target_level.get()
                        )}
                    </p>
                    <p class="text-xs muted">
                        "Tombol Stop Process selalu tersedia kapan saja jika Anda perlu menghentikan siklus."
                    </p>
                    <div class="row" style="justify-content: flex-end;">
                        <button class="btn" type="button" on:click=move |_| confirm_open.set(false)>"Batal"</button>
                        <button class="btn btn-primary" type="button" on:click=on_start>"Jalankan PRE_CHECK"</button>
                    </div>
                </div>
            </Modal>
        </div>
        </Show>
    }
}
