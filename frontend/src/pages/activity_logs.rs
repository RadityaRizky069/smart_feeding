use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use crate::pages::fmt_datetime;
use aquasense_shared::ActivityLogItem;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn ActivityLogsPage() -> impl IntoView {
    let category = RwSignal::new("all".to_string());
    let status = RwSignal::new("all".to_string());
    let date = RwSignal::new(String::new());
    let logs = RwSignal::new(Vec::<ActivityLogItem>::new());
    let loading = RwSignal::new(true);

    let fetch = move || {
        let c = category.get_untracked();
        let s = status.get_untracked();
        let d = date.get_untracked();
        loading.set(true);
        spawn_local(async move {
            if let Ok(list) = crate::api::fetch_logs(&c, &s, &d).await {
                logs.set(list);
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        let _ = category.get();
        let _ = status.get();
        let _ = date.get();
        fetch();
    });

    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Activity Logs"</h1>
                    <p class="page-subtitle">
                        "Catatan audit seluruh aktivitas feeding, pergantian air, peringatan sensor, status perangkat, dan sistem langsung dari SQLite."
                    </p>
                </div>
                <button class="btn btn-sm" type="button" on:click=move |_| fetch()>
                    <Icon name="refresh" size=15 />
                    "Segarkan Log"
                </button>
            </div>

            <GlassCard>
                <div class="grid-3">
                    <div class="field">
                        <label>"Kategori"</label>
                        <select class="select" prop:value=move || category.get() on:change=move |ev| category.set(event_target_value(&ev))>
                            <option value="all">"Semua Kategori"</option>
                            <option value="feeding">"Feeding"</option>
                            <option value="water_change">"Water Change"</option>
                            <option value="sensor_alert">"Sensor Alert"</option>
                            <option value="device_status">"Device Status"</option>
                            <option value="system">"System Events"</option>
                        </select>
                    </div>
                    <div class="field">
                        <label>"Status"</label>
                        <select class="select" prop:value=move || status.get() on:change=move |ev| status.set(event_target_value(&ev))>
                            <option value="all">"Semua Status"</option>
                            <option value="success">"Success"</option>
                            <option value="failed">"Failed"</option>
                            <option value="warning">"Warning"</option>
                            <option value="pending">"Pending"</option>
                        </select>
                    </div>
                    <div class="field">
                        <label>"Tanggal"</label>
                        <input class="input" type="date" prop:value=move || date.get() on:input=move |ev| date.set(event_target_value(&ev)) />
                    </div>
                </div>
            </GlassCard>

            <GlassCard>
                {move || if loading.get() {
                    view! { <div class="skeleton" style="height: 220px;"></div> }.into_any()
                } else if logs.get().is_empty() {
                    view! {
                        <div class="empty-state">
                            <div style="font-weight: 600;">"Tidak ada log aktivitas yang sesuai filter."</div>
                            <button class="btn btn-sm" type="button" on:click=move |_| {
                                category.set("all".to_string());
                                status.set("all".to_string());
                                date.set(String::new());
                            }>"Reset Filter"</button>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="table-wrap">
                            <table class="glass-table">
                                <thead>
                                    <tr>
                                        <th>"Timestamp"</th>
                                        <th>"Kategori"</th>
                                        <th>"Aktivitas"</th>
                                        <th>"Detail"</th>
                                        <th>"Status"</th>
                                        <th>"Mode"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {logs.get().into_iter().map(|item| {
                                        let st_var = match item.status.as_str() {
                                            "success" => "success",
                                            "failed" => "danger",
                                            "warning" => "warning",
                                            _ => "info",
                                        };
                                        let cat_lbl = match item.category.as_str() {
                                            "feeding" => "Feeding",
                                            "water_change" => "Water Change",
                                            "sensor_alert" => "Sensor Alert",
                                            "device_status" => "Device Status",
                                            _ => "System",
                                        };
                                        view! {
                                            <tr>
                                                <td class="font-mono text-xs">{fmt_datetime(item.created_at)}</td>
                                                <td><StatusBadge variant="info" label=cat_lbl.to_string() /></td>
                                                <td style="font-weight: 600;">{item.title}</td>
                                                <td class="text-sm muted">{item.details}</td>
                                                <td><StatusBadge variant=st_var label=item.status /></td>
                                                <td>
                                                    {if item.is_simulated {
                                                        view! { <StatusBadge variant="sim" label="SIMULASI".to_string() /> }
                                                    } else {
                                                        view! { <StatusBadge variant="neutral" label="Hardware".to_string() /> }
                                                    }}
                                                </td>
                                            </tr>
                                        }
                                    }).collect_view()}
                                </tbody>
                            </table>
                        </div>
                    }.into_any()
                }}
            </GlassCard>
        </div>
    }
}
