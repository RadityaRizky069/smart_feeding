use crate::components::chart::SvgBarChart;
use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::modal::Modal;
use crate::components::status_badge::StatusBadge;
use crate::pages::fmt_datetime;
use crate::state::AppStore;
use aquasense_shared::{
    FeedingRunState, FeedingSchedule, ManualFeedRequest, UpsertFeedingScheduleRequest,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use uuid::Uuid;

const ALL_DAYS: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

#[component]
pub fn FeedingPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let schedules = RwSignal::new(Vec::<FeedingSchedule>::new());
    let loading = RwSignal::new(true);

    // Manual Feed controls
    let portion_size = RwSignal::new("sedang".to_string());
    let portion_grams = RwSignal::new(3.5_f64);
    let confirm_open = RwSignal::new(false);
    let sending_feed = RwSignal::new(false);

    // Schedule editor form
    let editing_id = RwSignal::new(Option::<String>::None);
    let form_label = RwSignal::new("Pakan Tambahan".to_string());
    let form_time = RwSignal::new("19:00".to_string());
    let form_portion = RwSignal::new("sedang".to_string());
    let form_grams = RwSignal::new(3.5_f64);
    let form_days = RwSignal::new(ALL_DAYS.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let saving_sched = RwSignal::new(false);

    let reload = move || {
        spawn_local(async move {
            if let Ok(st) = crate::api::fetch_feeding_status().await {
                store.feeding.set(Some(st));
            }
            if let Ok(list) = crate::api::fetch_feeding_schedules().await {
                schedules.set(list);
            }
            loading.set(false);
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
            .feeding
            .get_untracked()
            .map(|f| f.auto_enabled)
            .unwrap_or(false);
        spawn_local(async move {
            match crate::api::toggle_auto_feeding(&token, next_val).await {
                Ok(st) => {
                    store.feeding.set(Some(st));
                    store.push_toast(
                        "success",
                        "Automatic Feeding",
                        if next_val {
                            "Pemberian pakan otomatis diaktifkan."
                        } else {
                            "Pemberian pakan otomatis dinonaktifkan."
                        },
                    );
                }
                Err(e) => store.push_toast("danger", "Gagal Mengubah Status", e),
            }
        });
    };

    let on_confirm_feed = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            confirm_open.set(false);
            return;
        };
        if sending_feed.get_untracked() {
            return;
        }
        sending_feed.set(true);
        confirm_open.set(false);
        let req = ManualFeedRequest {
            command_id: format!("manual-feed-{}", Uuid::new_v4()),
            portion_size: portion_size.get_untracked(),
            portion_grams: portion_grams.get_untracked(),
        };
        spawn_local(async move {
            match crate::api::trigger_manual_feed(&token, &req).await {
                Ok(res) => {
                    store.push_toast("info", "Perintah Pakan Dikirim", res.message);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Pemberian Pakan Ditolak", e),
            }
            sending_feed.set(false);
        });
    };

    let on_save_schedule = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        if saving_sched.get_untracked() {
            return;
        }
        saving_sched.set(true);
        let req = UpsertFeedingScheduleRequest {
            label: form_label.get_untracked(),
            time_hhmm: form_time.get_untracked(),
            days: form_days.get_untracked(),
            portion_size: form_portion.get_untracked(),
            portion_grams: form_grams.get_untracked(),
            enabled: true,
        };
        let edit_target = editing_id.get_untracked();
        spawn_local(async move {
            let res = match edit_target {
                Some(id) => crate::api::update_feeding_schedule(&token, &id, &req).await,
                None => crate::api::create_feeding_schedule(&token, &req).await,
            };
            match res {
                Ok(_) => {
                    store.push_toast(
                        "success",
                        "Jadwal Tersimpan",
                        "Jadwal pemberian pakan berhasil disimpan ke database.",
                    );
                    editing_id.set(None);
                    form_label.set("Pakan Tambahan".to_string());
                    reload();
                }
                Err(e) => store.push_toast("danger", "Validasi Jadwal Gagal", e),
            }
            saving_sched.set(false);
        });
    };

    let feeding_bars = Signal::derive(move || {
        let logs = store
            .feeding
            .get()
            .map(|f| f.recent_logs)
            .unwrap_or_default();
        let mut counts: Vec<(String, f64)> = Vec::new();
        for log in logs.iter().take(7).rev() {
            let lbl = fmt_datetime(log.executed_at)
                .chars()
                .take(5)
                .collect::<String>();
            if let Some(entry) = counts.iter_mut().find(|(k, _)| k == &lbl) {
                entry.1 += log.portion_grams;
            } else {
                counts.push((lbl, log.portion_grams));
            }
        }
        counts
    });

    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Automatic Feeding System"</h1>
                    <p class="page-subtitle">
                        "Kontrol pemberian pakan otomatis, pakan manual dengan proteksi perintah ganda, dan manajemen jadwal."
                    </p>
                </div>
                {move || {
                    let f = store.feeding.get();
                    view! {
                        <StatusBadge
                            variant=if f.as_ref().map(|x| x.run_state == FeedingRunState::Feeding).unwrap_or(false) { "info" } else { "success" }
                            label=f.as_ref().map(|x| x.feeder_device_status.clone()).unwrap_or_else(|| "Siap".to_string())
                            pulse=true
                        />
                    }
                }}
            </div>

            // Status Overview Strip
            <div class="grid-4">
                {move || {
                    let f = store.feeding.get();
                    let auto_on = f.as_ref().map(|x| x.auto_enabled).unwrap_or(false);
                    let today_txt = format!(
                        "{} / {}x",
                        f.as_ref().map(|x| x.today_count).unwrap_or(0),
                        f.as_ref().map(|x| x.max_per_day).unwrap_or(6)
                    );
                    let next_time = f
                        .as_ref()
                        .and_then(|x| x.next_schedule.as_ref())
                        .map(|s| s.time_hhmm.clone())
                        .unwrap_or_else(|| "-".to_string());
                    let next_label = f
                        .as_ref()
                        .and_then(|x| x.next_schedule.as_ref())
                        .map(|s| s.label.clone())
                        .unwrap_or_else(|| "Tidak ada".to_string());
                    let last_time = f
                        .as_ref()
                        .and_then(|x| x.last_feeding.as_ref())
                        .map(|l| fmt_datetime(l.executed_at))
                        .unwrap_or_else(|| "Belum ada".to_string());
                    let last_meta = f
                        .as_ref()
                        .and_then(|x| x.last_feeding.as_ref())
                        .map(|l| format!("{} • {:.1} g", l.source, l.portion_grams))
                        .unwrap_or_default();
                    view! {
                        <GlassCard interactive=true>
                            <div class="row-between">
                                <span class="text-xs muted">"Otomatisasi Pakan"</span>
                                <button
                                    type="button"
                                    class=if auto_on { "switch active" } else { "switch" }
                                    aria-label="Toggle Automatic Feeding"
                                    on:click=on_toggle_auto
                                >
                                    <span class="switch-knob"></span>
                                </button>
                            </div>
                            <div style="font-size: 1.35rem; font-weight: 700; margin-top: 8px;">
                                {if auto_on { "Aktif (ON)" } else { "Nonaktif (OFF)" }}
                            </div>
                        </GlassCard>

                        <GlassCard interactive=true>
                            <div class="text-xs muted">"Pemberian Hari Ini"</div>
                            <div style="font-size: 1.5rem; font-weight: 700; color: var(--text-primary); margin-top: 8px;">
                                {today_txt}
                            </div>
                        </GlassCard>

                        <GlassCard interactive=true>
                            <div class="text-xs muted">"Jadwal Berikutnya"</div>
                            <div style="font-size: 1.35rem; font-weight: 700; color: var(--text-primary); margin-top: 8px;">
                                {next_time}
                            </div>
                            <div class="text-xs muted">
                                {next_label}
                            </div>
                        </GlassCard>

                        <GlassCard interactive=true>
                            <div class="text-xs muted">"Pakan Terakhir"</div>
                            <div style="font-size: 1rem; font-weight: 700; margin-top: 10px;">
                                {last_time}
                            </div>
                            <div class="text-xs muted">
                                {last_meta}
                            </div>
                        </GlassCard>
                    }
                }}
            </div>

            // Manual Feed Control + Mini Feeder Animation + Frequency Chart
            <div class="grid-2">
                <GlassCard>
                    <div class="col" style="gap: 16px;">
                        <div class="row-between">
                            <h3 class="section-title">"Kontrol Pakan Manual (Feed Now)"</h3>
                            {move || {
                                let active = store.feeding.get().map(|f| f.run_state == FeedingRunState::Feeding).unwrap_or(false);
                                active.then(|| view! { <StatusBadge variant="info" label="FEEDING BERJALAN".to_string() pulse=true /> })
                            }}
                        </div>

                        // Neutral Liquid Glass Feeder Activity Strip
                        <div class="glass-subpanel">
                            {move || {
                                let is_feeding = store.feeding.get().map(|f| f.run_state == FeedingRunState::Feeding).unwrap_or(false);
                                view! {
                                    <div class="row-between">
                                        <div class="col" style="gap: 4px;">
                                            <span style="font-weight: 500;">
                                                {if is_feeding { "Feeder sedang menabur pakan" } else { "Feeder dalam status siaga" }}
                                            </span>
                                            <span class="text-xs muted">
                                                "Perintah dilindungi ID unik, jeda cooldown, dan batas harian backend."
                                            </span>
                                        </div>
                                        {is_feeding.then(|| view! {
                                            <svg width="48" height="44" viewBox="0 0 48 44" aria-hidden="true">
                                                <circle class="aq-pellet" cx="14" cy="4" r="2.6" fill="#E6C280"/>
                                                <circle class="aq-pellet aq-pellet-2" cx="24" cy="2" r="2.4" fill="#D8AC6C"/>
                                                <circle class="aq-pellet aq-pellet-3" cx="34" cy="5" r="2.6" fill="#E6C280"/>
                                            </svg>
                                        })}
                                    </div>
                                }
                            }}
                        </div>

                        <div class="form-grid">
                            <div class="field">
                                <label>"Pilihan Porsi Pakan"</label>
                                <select
                                    class="select"
                                    prop:value=move || portion_size.get()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        let g = match v.as_str() {
                                            "kecil" => 2.0,
                                            "besar" => 5.5,
                                            _ => 3.5,
                                        };
                                        portion_size.set(v);
                                        portion_grams.set(g);
                                    }
                                >
                                    <option value="kecil">"Kecil (2.0 g)"</option>
                                    <option value="sedang">"Sedang (3.5 g)"</option>
                                    <option value="besar">"Besar (5.5 g)"</option>
                                    <option value="kustom">"Kustom"</option>
                                </select>
                            </div>
                            <div class="field">
                                <label>"Jumlah Porsi (gram)"</label>
                                <input
                                    class="input"
                                    type="number"
                                    step="0.5"
                                    min="0.5"
                                    max="50"
                                    prop:value=move || format!("{:.1}", portion_grams.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            portion_grams.set(v);
                                        }
                                    }
                                />
                            </div>
                        </div>

                        <div class="row-between row-wrap">
                            <span class="text-xs muted">
                                "Proteksi anti double-click, ID perintah unik, dan batas harian diverifikasi di backend."
                            </span>
                            <button
                                class="btn btn-primary"
                                type="button"
                                disabled=move || {
                                    sending_feed.get()
                                        || store.feeding.get().map(|f| f.run_state == FeedingRunState::Feeding).unwrap_or(false)
                                }
                                on:click=move |_| confirm_open.set(true)
                            >
                                <Icon name="feeding" size=17 />
                                {move || if sending_feed.get() { "Mengirim..." } else { "Feed Now" }}
                            </button>
                        </div>
                    </div>
                </GlassCard>

                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <div class="row-between">
                            <h3 class="section-title">"Grafik Konsumsi Pakan Terbaru"</h3>
                            <StatusBadge variant="info" label="Gram / Hari".to_string() />
                        </div>
                        <SvgBarChart bars=feeding_bars unit="g" color="rgba(255, 255, 255, 0.82)" />
                    </div>
                </GlassCard>
            </div>

            // Feeding Schedule Management (Add/Edit + List)
            <div class="grid-2">
                <GlassCard>
                    <form class="col" style="gap: 14px;" on:submit=on_save_schedule>
                        <div class="row-between">
                            <h3 class="section-title">
                                {move || if editing_id.get().is_some() { "Edit Jadwal Pakan" } else { "Tambah Jadwal Pakan" }}
                            </h3>
                            {move || editing_id.get().is_some().then(|| view! {
                                <button
                                    type="button"
                                    class="btn btn-ghost btn-sm"
                                    on:click=move |_| editing_id.set(None)
                                >"Batal Edit"</button>
                            })}
                        </div>
                        <div class="form-grid">
                            <div class="field">
                                <label>"Nama Jadwal"</label>
                                <input
                                    class="input"
                                    type="text"
                                    prop:value=move || form_label.get()
                                    on:input=move |ev| form_label.set(event_target_value(&ev))
                                    required
                                />
                            </div>
                            <div class="field">
                                <label>"Jam Pelaksanaan (WIB)"</label>
                                <input
                                    class="input"
                                    type="time"
                                    prop:value=move || form_time.get()
                                    on:input=move |ev| form_time.set(event_target_value(&ev))
                                    required
                                />
                            </div>
                            <div class="field">
                                <label>"Ukuran Porsi"</label>
                                <select
                                    class="select"
                                    prop:value=move || form_portion.get()
                                    on:change=move |ev| {
                                        let v = event_target_value(&ev);
                                        let g = match v.as_str() {
                                            "kecil" => 2.0,
                                            "besar" => 5.5,
                                            _ => 3.5,
                                        };
                                        form_portion.set(v);
                                        form_grams.set(g);
                                    }
                                >
                                    <option value="kecil">"Kecil"</option>
                                    <option value="sedang">"Sedang"</option>
                                    <option value="besar">"Besar"</option>
                                </select>
                            </div>
                            <div class="field">
                                <label>"Berat (gram)"</label>
                                <input
                                    class="input"
                                    type="number"
                                    step="0.5"
                                    min="0.5"
                                    max="50"
                                    prop:value=move || format!("{:.1}", form_grams.get())
                                    on:input=move |ev| {
                                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                                            form_grams.set(v);
                                        }
                                    }
                                />
                            </div>
                        </div>

                        <div class="field">
                            <label>"Hari Aktif"</label>
                            <div class="day-pills">
                                {ALL_DAYS.into_iter().map(|day| {
                                    let day_s = day.to_string();
                                    let day_s2 = day_s.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class=move || if form_days.get().contains(&day_s) { "day-pill selected" } else { "day-pill" }
                                            on:click=move |_| {
                                                form_days.update(|list| {
                                                    if let Some(pos) = list.iter().position(|d| d == &day_s2) {
                                                        list.remove(pos);
                                                    } else {
                                                        list.push(day_s2.clone());
                                                    }
                                                });
                                            }
                                        >{day}</button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        <div class="row" style="justify-content: flex-end;">
                            <button class="btn btn-primary" type="submit" disabled=move || saving_sched.get()>
                                <Icon name="plus" size=16 />
                                {move || if saving_sched.get() { "Menyimpan..." } else { "Simpan Jadwal" }}
                            </button>
                        </div>
                    </form>
                </GlassCard>

                <GlassCard>
                    <div class="col" style="gap: 14px;">
                        <h3 class="section-title">"Daftar Jadwal Pemberian Pakan"</h3>
                        {move || if loading.get() {
                            view! { <div class="skeleton" style="height: 160px;"></div> }.into_any()
                        } else if schedules.get().is_empty() {
                            view! { <div class="empty-state">"Belum ada jadwal pemberian pakan."</div> }.into_any()
                        } else {
                            view! {
                                <div class="timeline-list">
                                    {schedules.get().into_iter().map(|s| {
                                        let s_edit = s.clone();
                                        let s_toggle = s.clone();
                                        let id_del = s.id.clone();
                                        view! {
                                            <div class="timeline-item">
                                                <div class="row" style="gap: 14px;">
                                                    <div class="timeline-time">{s.time_hhmm.clone()}</div>
                                                    <div class="col" style="gap: 3px;">
                                                        <div style="font-weight: 700;">{s.label.clone()}</div>
                                                        <div class="text-xs muted">
                                                            {format!("{} ({:.1} g) • {}", s.portion_size, s.portion_grams, s.days.join(", "))}
                                                        </div>
                                                    </div>
                                                </div>
                                                <div class="row" style="gap: 8px;">
                                                    <button
                                                        type="button"
                                                        class=if s.enabled { "switch active" } else { "switch" }
                                                        aria-label="Aktifkan/nonaktifkan jadwal"
                                                        on:click=move |_| {
                                                            let Some(token) = store.require_auth_or_prompt() else { return; };
                                                            let target = s_toggle.clone();
                                                            spawn_local(async move {
                                                                let req = UpsertFeedingScheduleRequest {
                                                                    label: target.label,
                                                                    time_hhmm: target.time_hhmm,
                                                                    days: target.days,
                                                                    portion_size: target.portion_size,
                                                                    portion_grams: target.portion_grams,
                                                                    enabled: !target.enabled,
                                                                };
                                                                match crate::api::update_feeding_schedule(&token, &target.id, &req).await {
                                                                    Ok(_) => reload(),
                                                                    Err(e) => store.push_toast("danger", "Gagal Update", e),
                                                                }
                                                            });
                                                        }
                                                    >
                                                        <span class="switch-knob"></span>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="btn btn-sm"
                                                        on:click=move |_| {
                                                            editing_id.set(Some(s_edit.id.clone()));
                                                            form_label.set(s_edit.label.clone());
                                                            form_time.set(s_edit.time_hhmm.clone());
                                                            form_portion.set(s_edit.portion_size.clone());
                                                            form_grams.set(s_edit.portion_grams);
                                                            form_days.set(s_edit.days.clone());
                                                        }
                                                    >"Edit"</button>
                                                    <button
                                                        type="button"
                                                        class="btn btn-danger btn-sm"
                                                        on:click=move |_| {
                                                            let Some(token) = store.require_auth_or_prompt() else { return; };
                                                            let id = id_del.clone();
                                                            spawn_local(async move {
                                                                match crate::api::delete_feeding_schedule(&token, &id).await {
                                                                    Ok(_) => {
                                                                        store.push_toast("info", "Jadwal Dihapus", "Jadwal pakan telah dihapus.");
                                                                        reload();
                                                                    }
                                                                    Err(e) => store.push_toast("danger", "Gagal Hapus", e),
                                                                }
                                                            });
                                                        }
                                                    ><Icon name="trash" size=14 /></button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                </GlassCard>
            </div>

            // Feeding History Table
            <GlassCard>
                <div class="col" style="gap: 14px;">
                    <h3 class="section-title">"Riwayat Pemberian Pakan"</h3>
                    <div class="table-wrap">
                        <table class="glass-table">
                            <thead>
                                <tr>
                                    <th>"Tanggal & Waktu"</th>
                                    <th>"Porsi"</th>
                                    <th>"Sumber"</th>
                                    <th>"Status"</th>
                                    <th>"Mode"</th>
                                </tr>
                            </thead>
                            <tbody>
                                {move || {
                                    let logs = store.feeding.get().map(|f| f.recent_logs).unwrap_or_default();
                                    if logs.is_empty() {
                                        return view! {
                                            <tr><td colspan="5" class="muted" style="text-align:center;">"Belum ada riwayat pemberian pakan."</td></tr>
                                        }.into_any();
                                    }
                                    logs.into_iter().map(|log| {
                                        let st_var = if log.status == "success" { "success" } else { "danger" };
                                        view! {
                                            <tr>
                                                <td class="font-mono text-sm">{fmt_datetime(log.executed_at)}</td>
                                                <td>{format!("{} ({:.1} g)", log.portion_size, log.portion_grams)}</td>
                                                <td><StatusBadge variant="info" label=log.source /></td>
                                                <td><StatusBadge variant=st_var label=log.status /></td>
                                                <td>
                                                    {if log.is_simulated {
                                                        view! { <StatusBadge variant="sim" label="SIMULASI".to_string() /> }
                                                    } else {
                                                        view! { <StatusBadge variant="neutral" label="Hardware".to_string() /> }
                                                    }}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view().into_any()
                                }}
                            </tbody>
                        </table>
                    </div>
                </div>
            </GlassCard>

            // Confirmation Modal for Feed Now
            <Modal
                open=Signal::derive(move || confirm_open.get())
                title="Konfirmasi Pemberian Pakan Manual".to_string()
                on_close=Callback::new(move |_| confirm_open.set(false))
            >
                <div class="col" style="gap: 16px;">
                    <p class="text-sm">
                        {move || format!(
                            "Perintah pemberian pakan porsi {} ({:.1} gram) akan dikirim melalui backend Rust dan dicatat ke database.",
                            portion_size.get(),
                            portion_grams.get()
                        )}
                    </p>
                    <div class="safety-banner">
                        <Icon name="shield" size=18 />
                        <span>"Pada Simulation Mode, feeder hanya disimulasikan secara visual dan tidak mengaktifkan perangkat fisik."</span>
                    </div>
                    <div class="row" style="justify-content: flex-end;">
                        <button class="btn" type="button" on:click=move |_| confirm_open.set(false)>"Batal"</button>
                        <button class="btn btn-primary" type="button" on:click=on_confirm_feed>"Konfirmasi & Jalankan"</button>
                    </div>
                </div>
            </Modal>
        </div>
    }
}
