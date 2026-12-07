use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use crate::pages::fmt_datetime;
use crate::state::AppStore;
use aquasense_shared::NotificationItem;
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn NotificationsPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let items = RwSignal::new(Vec::<NotificationItem>::new());
    let loading = RwSignal::new(true);

    let reload = move || {
        spawn_local(async move {
            if let Ok(res) = crate::api::fetch_notifications().await {
                store.unread_notifications.set(res.unread_count);
                items.set(res.items);
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        reload();
    });

    let on_mark_all = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        spawn_local(async move {
            match crate::api::mark_all_notifications_read(&token).await {
                Ok(_) => {
                    store.push_toast(
                        "success",
                        "Notifikasi",
                        "Semua notifikasi ditandai sudah dibaca.",
                    );
                    reload();
                }
                Err(e) => store.push_toast("danger", "Gagal", e),
            }
        });
    };

    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Notifications"</h1>
                    <p class="page-subtitle">
                        "Pusat peringatan kondisi suhu, pH, level air, perangkat offline, feeding, dan pergantian air."
                    </p>
                </div>
                <div class="row">
                    <StatusBadge
                        variant="info"
                        label=format!("{} Belum Dibaca", store.unread_notifications.get())
                    />
                    <button class="btn btn-primary btn-sm" type="button" on:click=on_mark_all>
                        "Tandai Semua Dibaca"
                    </button>
                </div>
            </div>

            <GlassCard>
                {move || if loading.get() {
                    view! { <div class="skeleton" style="height: 200px;"></div> }.into_any()
                } else if items.get().is_empty() {
                    view! {
                        <div class="empty-state">
                            <Icon name="bell" size=28 />
                            <div style="font-weight: 600;">"Tidak ada notifikasi saat ini."</div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="timeline-list">
                            {items.get().into_iter().map(|n| {
                                let sev_var = match n.severity.as_str() {
                                    "critical" => "danger",
                                    "warning" => "warning",
                                    _ => "info",
                                };
                                let sev_lbl = match n.severity.as_str() {
                                    "critical" => "Kritis",
                                    "warning" => "Peringatan",
                                    _ => "Informasi",
                                };
                                let id = n.id.clone();
                                let unread_style = if !n.is_read {
                                    "border-color: rgba(255, 255, 255, 0.34); background: rgba(255, 255, 255, 0.11);"
                                } else {
                                    "opacity: 0.72;"
                                };
                                view! {
                                    <div class="timeline-item" style=unread_style>
                                        <div class="col" style="gap: 5px; flex: 1;">
                                            <div class="row-wrap">
                                                <StatusBadge variant=sev_var label=sev_lbl.to_string() pulse=!n.is_read />
                                                <strong style="font-size: 0.95rem;">{n.title}</strong>
                                                <span class="text-xs muted font-mono">{fmt_datetime(n.created_at)}</span>
                                            </div>
                                            <p class="text-sm muted">{n.message}</p>
                                        </div>
                                        {(!n.is_read).then(|| view! {
                                            <button
                                                type="button"
                                                class="btn btn-sm"
                                                on:click=move |_| {
                                                    let Some(token) = store.require_auth_or_prompt() else { return; };
                                                    let nid = id.clone();
                                                    spawn_local(async move {
                                                        match crate::api::mark_notification_read(&token, &nid).await {
                                                            Ok(_) => reload(),
                                                            Err(e) => store.push_toast("danger", "Gagal", e),
                                                        }
                                                    });
                                                }
                                            >"Tandai Dibaca"</button>
                                        })}
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    }.into_any()
                }}
            </GlassCard>
        </div>
    }
}
