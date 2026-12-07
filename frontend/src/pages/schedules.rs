use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use crate::state::AppStore;
use aquasense_shared::{
    FeedingSchedule, UpsertFeedingScheduleRequest, UpsertWaterChangeScheduleRequest,
    WaterChangeSchedule,
};
use leptos::prelude::*;
use leptos::task::spawn_local;

const DAYS: [&str; 7] = ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"];

#[component]
pub fn SchedulesPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let active_tab = RwSignal::new("feeding".to_string());
    let selected_day = RwSignal::new("Semua".to_string());
    let feed_schedules = RwSignal::new(Vec::<FeedingSchedule>::new());
    let wc_schedules = RwSignal::new(Vec::<WaterChangeSchedule>::new());
    let loading = RwSignal::new(true);

    // Water change schedule form
    let wc_edit_id = RwSignal::new(Option::<String>::None);
    let wc_label = RwSignal::new("Pergantian Air Rutin".to_string());
    let wc_time = RwSignal::new("08:30".to_string());
    let wc_pct = RwSignal::new(25.0_f64);
    let wc_target = RwSignal::new(88.0_f64);
    let wc_days = RwSignal::new(vec!["Rab".to_string(), "Min".to_string()]);

    // Feeding schedule form
    let f_edit_id = RwSignal::new(Option::<String>::None);
    let f_label = RwSignal::new("Jadwal Pakan Baru".to_string());
    let f_time = RwSignal::new("18:30".to_string());
    let f_portion = RwSignal::new("sedang".to_string());
    let f_grams = RwSignal::new(3.5_f64);
    let f_days = RwSignal::new(DAYS.iter().map(|s| s.to_string()).collect::<Vec<_>>());

    let reload = move || {
        spawn_local(async move {
            if let Ok(fs) = crate::api::fetch_feeding_schedules().await {
                feed_schedules.set(fs);
            }
            if let Ok(ws) = crate::api::fetch_water_change_schedules().await {
                wc_schedules.set(ws);
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        reload();
    });

    let on_save_feed = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        let req = UpsertFeedingScheduleRequest {
            label: f_label.get_untracked(),
            time_hhmm: f_time.get_untracked(),
            days: f_days.get_untracked(),
            portion_size: f_portion.get_untracked(),
            portion_grams: f_grams.get_untracked(),
            enabled: true,
        };
        let edit_id = f_edit_id.get_untracked();
        spawn_local(async move {
            let res = match edit_id {
                Some(id) => crate::api::update_feeding_schedule(&token, &id, &req).await,
                None => crate::api::create_feeding_schedule(&token, &req).await,
            };
            match res {
                Ok(_) => {
                    store.push_toast(
                        "success",
                        "Jadwal Pakan Disimpan",
                        "Jadwal berhasil diperbarui.",
                    );
                    f_edit_id.set(None);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Gagal Menyimpan", e),
            }
        });
    };

    let on_save_wc = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        let req = UpsertWaterChangeScheduleRequest {
            label: wc_label.get_untracked(),
            time_hhmm: wc_time.get_untracked(),
            days: wc_days.get_untracked(),
            target_change_percent: wc_pct.get_untracked(),
            target_level_percent: wc_target.get_untracked(),
            enabled: true,
        };
        let edit_id = wc_edit_id.get_untracked();
        spawn_local(async move {
            let res = match edit_id {
                Some(id) => crate::api::update_water_change_schedule(&token, &id, &req).await,
                None => crate::api::create_water_change_schedule(&token, &req).await,
            };
            match res {
                Ok(_) => {
                    store.push_toast(
                        "success",
                        "Jadwal Pergantian Air Disimpan",
                        "Jadwal berhasil diperbarui.",
                    );
                    wc_edit_id.set(None);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Gagal Menyimpan", e),
            }
        });
    };

    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Schedule Management"</h1>
                    <p class="page-subtitle">
                        "Atur seluruh jadwal otomatisasi pemberian pakan dan pergantian air dalam tampilan kalender & timeline."
                    </p>
                </div>
                <div class="tabs">
                    <button
                        type="button"
                        class=move || if active_tab.get() == "feeding" { "tab-btn active" } else { "tab-btn" }
                        on:click=move |_| active_tab.set("feeding".to_string())
                    >"Feeding Schedule"</button>
                    <button
                        type="button"
                        class=move || if active_tab.get() == "water" { "tab-btn active" } else { "tab-btn" }
                        on:click=move |_| active_tab.set("water".to_string())
                    >"Water Change Schedule"</button>
                </div>
            </div>

            // Calendar-style weekly day selector strip
            <GlassCard>
                <div class="row-between row-wrap">
                    <div class="row" style="gap: 8px;">
                        <Icon name="schedules" size=18 />
                        <span style="font-weight: 600;">"Filter Hari Mingguan"</span>
                    </div>
                    <div class="day-pills">
                        <button
                            type="button"
                            class=move || if selected_day.get() == "Semua" { "day-pill selected" } else { "day-pill" }
                            on:click=move |_| selected_day.set("Semua".to_string())
                        >"Semua Hari"</button>
                        {DAYS.into_iter().map(|d| {
                            view! {
                                <button
                                    type="button"
                                    class=move || if selected_day.get() == d { "day-pill selected" } else { "day-pill" }
                                    on:click=move |_| selected_day.set(d.to_string())
                                >{d}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </GlassCard>

            {move || if active_tab.get() == "feeding" {
                view! {
                    <div class="grid-2">
                        <GlassCard>
                            <form class="col" style="gap: 14px;" on:submit=on_save_feed>
                                <div class="row-between">
                                    <h3 class="section-title">
                                        {move || if f_edit_id.get().is_some() { "Edit Jadwal Pakan" } else { "Tambah Jadwal Pakan" }}
                                    </h3>
                                    {move || f_edit_id.get().is_some().then(|| view! {
                                        <button type="button" class="btn btn-ghost btn-sm" on:click=move |_| f_edit_id.set(None)>"Batal"</button>
                                    })}
                                </div>
                                <div class="form-grid">
                                    <div class="field">
                                        <label>"Label Jadwal"</label>
                                        <input class="input" type="text" prop:value=move || f_label.get() on:input=move |ev| f_label.set(event_target_value(&ev)) required />
                                    </div>
                                    <div class="field">
                                        <label>"Waktu (HH:MM)"</label>
                                        <input class="input" type="time" prop:value=move || f_time.get() on:input=move |ev| f_time.set(event_target_value(&ev)) required />
                                    </div>
                                    <div class="field">
                                        <label>"Ukuran Porsi"</label>
                                        <select class="select" prop:value=move || f_portion.get() on:change=move |ev| f_portion.set(event_target_value(&ev))>
                                            <option value="kecil">"Kecil"</option>
                                            <option value="sedang">"Sedang"</option>
                                            <option value="besar">"Besar"</option>
                                        </select>
                                    </div>
                                    <div class="field">
                                        <label>"Gram"</label>
                                        <input class="input" type="number" step="0.5" min="0.5" max="50" prop:value=move || format!("{:.1}", f_grams.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { f_grams.set(v); } } />
                                    </div>
                                </div>
                                <div class="field">
                                    <label>"Pengulangan Hari"</label>
                                    <div class="day-pills">
                                        {DAYS.into_iter().map(|d| {
                                            let ds = d.to_string();
                                            let ds2 = ds.clone();
                                            view! {
                                                <button type="button"
                                                    class=move || if f_days.get().contains(&ds) { "day-pill selected" } else { "day-pill" }
                                                    on:click=move |_| {
                                                        f_days.update(|l| {
                                                            if let Some(i) = l.iter().position(|x| x == &ds2) { l.remove(i); } else { l.push(ds2.clone()); }
                                                        });
                                                    }
                                                >{d}</button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                                <div class="row" style="justify-content: flex-end;">
                                    <button class="btn btn-primary" type="submit">"Simpan Jadwal Pakan"</button>
                                </div>
                            </form>
                        </GlassCard>

                        <GlassCard>
                            <div class="col" style="gap: 14px;">
                                <h3 class="section-title">"Timeline Pemberian Pakan"</h3>
                                {move || {
                                    if loading.get() {
                                        return view! { <div class="skeleton" style="height: 150px;"></div> }.into_any();
                                    }
                                    let day_filter = selected_day.get();
                                    let items: Vec<_> = feed_schedules
                                        .get()
                                        .into_iter()
                                        .filter(|s| day_filter == "Semua" || s.days.iter().any(|d| d == &day_filter))
                                        .collect();
                                    if items.is_empty() {
                                        return view! { <div class="empty-state">"Tidak ada jadwal pakan pada hari terpilih."</div> }.into_any();
                                    }
                                    view! {
                                        <div class="timeline-list">
                                            {items.into_iter().map(|s| {
                                                let s_edit = s.clone();
                                                let s_tog = s.clone();
                                                let del_id = s.id.clone();
                                                view! {
                                                    <div class="timeline-item">
                                                        <div class="row" style="gap: 14px;">
                                                            <div class="timeline-time">{s.time_hhmm.clone()}</div>
                                                            <div class="col" style="gap: 3px;">
                                                                <div style="font-weight: 700;">{s.label.clone()}</div>
                                                                <div class="text-xs muted">{format!("{} ({:.1} g) • {}", s.portion_size, s.portion_grams, s.days.join(", "))}</div>
                                                            </div>
                                                        </div>
                                                        <div class="row" style="gap: 8px;">
                                                            <StatusBadge variant=if s.enabled { "success" } else { "neutral" } label=if s.enabled { "Aktif".to_string() } else { "Off".to_string() } />
                                                            <button type="button" class="btn btn-sm" on:click=move |_| {
                                                                let Some(token) = store.require_auth_or_prompt() else { return; };
                                                                let t = s_tog.clone();
                                                                spawn_local(async move {
                                                                    let req = UpsertFeedingScheduleRequest {
                                                                        label: t.label, time_hhmm: t.time_hhmm, days: t.days,
                                                                        portion_size: t.portion_size, portion_grams: t.portion_grams,
                                                                        enabled: !t.enabled,
                                                                    };
                                                                    let _ = crate::api::update_feeding_schedule(&token, &t.id, &req).await;
                                                                    reload();
                                                                });
                                                            }>{if s.enabled { "Nonaktifkan" } else { "Aktifkan" }}</button>
                                                            <button type="button" class="btn btn-sm" on:click=move |_| {
                                                                f_edit_id.set(Some(s_edit.id.clone()));
                                                                f_label.set(s_edit.label.clone());
                                                                f_time.set(s_edit.time_hhmm.clone());
                                                                f_portion.set(s_edit.portion_size.clone());
                                                                f_grams.set(s_edit.portion_grams);
                                                                f_days.set(s_edit.days.clone());
                                                            }>"Edit"</button>
                                                            <button type="button" class="btn btn-danger btn-sm" on:click=move |_| {
                                                                let Some(token) = store.require_auth_or_prompt() else { return; };
                                                                let id = del_id.clone();
                                                                spawn_local(async move {
                                                                    let _ = crate::api::delete_feeding_schedule(&token, &id).await;
                                                                    reload();
                                                                });
                                                            }><Icon name="trash" size=14 /></button>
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
                }.into_any()
            } else {
                view! {
                    <div class="grid-2">
                        <GlassCard>
                            <form class="col" style="gap: 14px;" on:submit=on_save_wc>
                                <div class="row-between">
                                    <h3 class="section-title">
                                        {move || if wc_edit_id.get().is_some() { "Edit Jadwal Pergantian Air" } else { "Tambah Jadwal Pergantian Air" }}
                                    </h3>
                                    {move || wc_edit_id.get().is_some().then(|| view! {
                                        <button type="button" class="btn btn-ghost btn-sm" on:click=move |_| wc_edit_id.set(None)>"Batal"</button>
                                    })}
                                </div>
                                <div class="form-grid">
                                    <div class="field">
                                        <label>"Label Jadwal"</label>
                                        <input class="input" type="text" prop:value=move || wc_label.get() on:input=move |ev| wc_label.set(event_target_value(&ev)) required />
                                    </div>
                                    <div class="field">
                                        <label>"Waktu (HH:MM)"</label>
                                        <input class="input" type="time" prop:value=move || wc_time.get() on:input=move |ev| wc_time.set(event_target_value(&ev)) required />
                                    </div>
                                    <div class="field">
                                        <label>"Target Pergantian (%)"</label>
                                        <input class="input" type="number" min="5" max="50" step="5" prop:value=move || format!("{:.0}", wc_pct.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { wc_pct.set(v); } } />
                                    </div>
                                    <div class="field">
                                        <label>"Target Level Akhir (%)"</label>
                                        <input class="input" type="number" min="55" max="95" step="1" prop:value=move || format!("{:.0}", wc_target.get()) on:input=move |ev| { if let Ok(v) = event_target_value(&ev).parse::<f64>() { wc_target.set(v); } } />
                                    </div>
                                </div>
                                <div class="field">
                                    <label>"Pengulangan Hari"</label>
                                    <div class="day-pills">
                                        {DAYS.into_iter().map(|d| {
                                            let ds = d.to_string();
                                            let ds2 = ds.clone();
                                            view! {
                                                <button type="button"
                                                    class=move || if wc_days.get().contains(&ds) { "day-pill selected" } else { "day-pill" }
                                                    on:click=move |_| {
                                                        wc_days.update(|l| {
                                                            if let Some(i) = l.iter().position(|x| x == &ds2) { l.remove(i); } else { l.push(ds2.clone()); }
                                                        });
                                                    }
                                                >{d}</button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                                <div class="row" style="justify-content: flex-end;">
                                    <button class="btn btn-primary" type="submit">"Simpan Jadwal Air"</button>
                                </div>
                            </form>
                        </GlassCard>

                        <GlassCard>
                            <div class="col" style="gap: 14px;">
                                <h3 class="section-title">"Timeline Pergantian Air"</h3>
                                {move || {
                                    let day_filter = selected_day.get();
                                    let items: Vec<_> = wc_schedules
                                        .get()
                                        .into_iter()
                                        .filter(|s| day_filter == "Semua" || s.days.iter().any(|d| d == &day_filter))
                                        .collect();
                                    if items.is_empty() {
                                        return view! { <div class="empty-state">"Tidak ada jadwal pergantian air pada hari terpilih."</div> }.into_any();
                                    }
                                    view! {
                                        <div class="timeline-list">
                                            {items.into_iter().map(|s| {
                                                let s_edit = s.clone();
                                                let s_tog = s.clone();
                                                let del_id = s.id.clone();
                                                view! {
                                                    <div class="timeline-item">
                                                        <div class="row" style="gap: 14px;">
                                                            <div class="timeline-time">{s.time_hhmm.clone()}</div>
                                                            <div class="col" style="gap: 3px;">
                                                                <div style="font-weight: 700;">{s.label.clone()}</div>
                                                                <div class="text-xs muted">{format!("Ganti {:.0}% → Target {:.0}% • {}", s.target_change_percent, s.target_level_percent, s.days.join(", "))}</div>
                                                            </div>
                                                        </div>
                                                        <div class="row" style="gap: 8px;">
                                                            <StatusBadge variant=if s.enabled { "success" } else { "neutral" } label=if s.enabled { "Aktif".to_string() } else { "Off".to_string() } />
                                                            <button type="button" class="btn btn-sm" on:click=move |_| {
                                                                let Some(token) = store.require_auth_or_prompt() else { return; };
                                                                let t = s_tog.clone();
                                                                spawn_local(async move {
                                                                    let req = UpsertWaterChangeScheduleRequest {
                                                                        label: t.label, time_hhmm: t.time_hhmm, days: t.days,
                                                                        target_change_percent: t.target_change_percent,
                                                                        target_level_percent: t.target_level_percent,
                                                                        enabled: !t.enabled,
                                                                    };
                                                                    let _ = crate::api::update_water_change_schedule(&token, &t.id, &req).await;
                                                                    reload();
                                                                });
                                                            }>{if s.enabled { "Nonaktifkan" } else { "Aktifkan" }}</button>
                                                            <button type="button" class="btn btn-sm" on:click=move |_| {
                                                                wc_edit_id.set(Some(s_edit.id.clone()));
                                                                wc_label.set(s_edit.label.clone());
                                                                wc_time.set(s_edit.time_hhmm.clone());
                                                                wc_pct.set(s_edit.target_change_percent);
                                                                wc_target.set(s_edit.target_level_percent);
                                                                wc_days.set(s_edit.days.clone());
                                                            }>"Edit"</button>
                                                            <button type="button" class="btn btn-danger btn-sm" on:click=move |_| {
                                                                let Some(token) = store.require_auth_or_prompt() else { return; };
                                                                let id = del_id.clone();
                                                                spawn_local(async move {
                                                                    let _ = crate::api::delete_water_change_schedule(&token, &id).await;
                                                                    reload();
                                                                });
                                                            }><Icon name="trash" size=14 /></button>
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
                }.into_any()
            }}
        </div>
    }
}
