use crate::components::{glass_card::GlassCard, status_badge::StatusBadge};
use crate::state::AppStore;
use leptos::{prelude::*, task::spawn_local};
use leptos_router::components::A;

#[component]
pub fn DevicesPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let info = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        spawn_local(async move {
            let text = match crate::api::fetch_devices().await {
                Ok(response) => format!(
                    "Channel {} · Pembaruan setiap {} detik",
                    response.channel_id, response.poll_interval_secs
                ),
                Err(e) => e,
            };
            info.try_set(Some(text));
        });
    });
    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Perangkat"</h1>
                    <p class="page-subtitle">"Semua pembacaan ESP32 dan perintah pakan melalui ThingSpeak."</p>
                </div>
            </div>
            <div class="grid-2">
                <GlassCard>
                    <div class="col" style="gap: 16px;">
                        <div class="row-between">
                            <h2 class="section-title">"ESP32 · ThingSpeak"</h2>
                            {move || {
                                let online=store.device.get().is_some_and(|d|d.connection_status=="online") && !store.data_stale.get();
                                view! {<StatusBadge variant=if online {"success"} else {"warning"}
                                    label=if online {"Online".to_string()} else {"Offline".to_string()} pulse=online />}
                            }}
                        </div>
                        <span class="text-sm">{move || info.get().unwrap_or_else(||"Memuat channel…".into())}</span>
                        <span class="text-sm muted">{move || store.latest_sensor.get().map(|s|format!("Entri #{} · {} WIB",s.id,crate::pages::fmt_datetime(s.recorded_at))).unwrap_or_else(||"Menunggu data sensor".into())}</span>
                        <div><A href="/monitoring" attr:class="btn btn-sm">"Lihat grafik"</A></div>
                    </div>
                </GlassCard>
                <GlassCard>
                    <div class="col" style="gap: 16px;">
                        <h2 class="section-title">"Servo pakan"</h2>
                        <span class="text-sm">"Field 7 · 90° untuk setiap perintah"</span>
                        <span class="text-sm muted">"Jeda minimal 16 detik. Pakan diblokir jika data sensor lebih lama dari 60 detik."</span>
                        <div><A href="/feeding" attr:class="btn btn-primary btn-sm">"Kontrol pakan"</A></div>
                    </div>
                </GlassCard>
            </div>
        </div>
    }
}
