use crate::components::glass_card::GlassCard;
use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use crate::pages::fmt_datetime;
use crate::state::AppStore;
use aquasense_shared::{DeviceMode, DevicesResponse, SwitchModeRequest};
use leptos::prelude::*;
use leptos::task::spawn_local;

#[component]
pub fn DevicesPage() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let data = RwSignal::new(Option::<DevicesResponse>::None);
    let testing_mqtt = RwSignal::new(false);
    let switching = RwSignal::new(false);
    let resetting = RwSignal::new(false);

    let reload = move || {
        spawn_local(async move {
            if let Ok(res) = crate::api::fetch_devices().await {
                if let Some(first) = res.devices.first() {
                    store.device.set(Some(first.clone()));
                }
                data.set(Some(res));
            }
        });
    };

    Effect::new(move |_| {
        reload();
    });

    let on_test_mqtt = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        testing_mqtt.set(true);
        spawn_local(async move {
            match crate::api::test_mqtt(&token).await {
                Ok(res) => {
                    let kind = if res.verified { "success" } else { "warning" };
                    store.push_toast(kind, "Pengujian MQTT", res.message);
                    reload();
                }
                Err(e) => store.push_toast("danger", "Uji MQTT Gagal", e),
            }
            testing_mqtt.set(false);
        });
    };

    let on_switch_mode = move |mode: DeviceMode| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        switching.set(true);
        spawn_local(async move {
            match crate::api::switch_device_mode(&token, &SwitchModeRequest { mode }).await {
                Ok(dev) => {
                    store.device.set(Some(dev));
                    store.push_toast(
                        "success",
                        "Mode Perangkat Diubah",
                        format!("Mode aktif: {:?}", mode),
                    );
                    reload();
                }
                Err(e) => store.push_toast("danger", "Perubahan Mode Ditolak", e),
            }
            switching.set(false);
        });
    };

    let on_reset_sim = move |_| {
        let Some(token) = store.require_auth_or_prompt() else {
            return;
        };
        resetting.set(true);
        spawn_local(async move {
            match crate::api::reset_simulator(&token).await {
                Ok(res) => store.push_toast("success", "Simulasi Direset", res.message),
                Err(e) => store.push_toast("danger", "Gagal Reset", e),
            }
            resetting.set(false);
        });
    };

    view! {
        <div class="col page-transition" style="gap: 22px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Device & IoT Management"</h1>
                    <p class="page-subtitle">
                        "Kelola perangkat AquaSense, status sensor & aktuator, verifikasi broker MQTT, dan perpindahan Simulation / Hardware Mode."
                    </p>
                </div>
                <button class="btn btn-sm" type="button" disabled=move || resetting.get() on:click=on_reset_sim>
                    <Icon name="refresh" size=15 />
                    {move || if resetting.get() { "Mereset..." } else { "Reset Simulasi" }}
                </button>
            </div>

            {move || match data.get() {
                None => view! { <div class="skeleton" style="height: 220px;"></div> }.into_any(),
                Some(resp) => {
                    let dev = resp.devices.first().cloned();
                    let mqtt = resp.mqtt.clone();
                    view! {
                        <div class="grid-2">
                            // Device Card
                            <GlassCard>
                                {match dev {
                                    None => view! { <div class="empty-state">"Belum ada perangkat terdaftar."</div> }.into_any(),
                                    Some(d) => {
                                        let is_sim = d.mode == DeviceMode::Simulation;
                                        view! {
                                            <div class="col" style="gap: 16px;">
                                                <div class="row-between">
                                                    <div class="row">
                                                        <div class="sensor-icon-wrap"><Icon name="device" size=20 /></div>
                                                        <div>
                                                            <div style="font-weight: 700; font-size: 1.05rem;">{d.name.clone()}</div>
                                                            <div class="text-xs muted font-mono">{format!("{} • {}", d.id, d.device_type)}</div>
                                                        </div>
                                                    </div>
                                                    <StatusBadge
                                                        variant=if d.connection_status == "online" { "success" } else { "danger" }
                                                        label=d.connection_status.clone()
                                                        pulse=true
                                                    />
                                                </div>

                                                <div class="grid-2">
                                                    <div class="glass-subpanel">
                                                        <div class="text-xs muted">"Mode Operasi"</div>
                                                        <div style="margin-top: 6px;">
                                                            {if is_sim {
                                                                view! { <StatusBadge variant="sim" label="Simulation Mode".to_string() /> }
                                                            } else {
                                                                view! { <StatusBadge variant="success" label="Hardware Mode (MQTT)".to_string() /> }
                                                            }}
                                                        </div>
                                                    </div>
                                                    <div class="glass-subpanel">
                                                        <div class="text-xs muted">"Firmware & Komunikasi"</div>
                                                        <div class="text-sm" style="font-weight: 600; margin-top: 4px;">
                                                            {d.firmware_version.unwrap_or_else(|| "Tidak tersedia".to_string())}
                                                        </div>
                                                        <div class="text-xs muted">{fmt_datetime(d.last_seen)}</div>
                                                    </div>
                                                </div>

                                                <div class="col" style="gap: 8px;">
                                                    <div class="text-xs muted" style="font-weight: 600;">"Ketersediaan Sensor & Aktuator"</div>
                                                    <div class="row-wrap">
                                                        <StatusBadge variant="success" label="Suhu & pH & Level".to_string() />
                                                        <StatusBadge variant=if d.has_turbidity_sensor { "success" } else { "neutral" } label="Turbidity".to_string() />
                                                        <StatusBadge variant=if d.has_do_sensor { "success" } else { "neutral" } label="Dissolved O2".to_string() />
                                                        <StatusBadge variant=if d.has_leak_sensor { "success" } else { "neutral" } label="Leak Sensor".to_string() />
                                                        <StatusBadge variant=if d.has_feeder_actuator { "info" } else { "neutral" } label="Auto Feeder".to_string() />
                                                        <StatusBadge variant=if d.has_drain_pump { "info" } else { "neutral" } label="Drain Pump".to_string() />
                                                        <StatusBadge variant=if d.has_fill_pump { "info" } else { "neutral" } label="Fill Pump".to_string() />
                                                    </div>
                                                </div>

                                                <div class="row-wrap" style="padding-top: 6px; border-top: 1px solid var(--glass-border);">
                                                    <button
                                                        type="button"
                                                        class=if is_sim { "btn btn-primary btn-sm" } else { "btn btn-sm" }
                                                        disabled=move || switching.get()
                                                        on:click=move |_| on_switch_mode(DeviceMode::Simulation)
                                                    >"Aktifkan Simulation Mode"</button>
                                                    <button
                                                        type="button"
                                                        class=if !is_sim { "btn btn-primary btn-sm" } else { "btn btn-sm" }
                                                        disabled=move || switching.get()
                                                        on:click=move |_| on_switch_mode(DeviceMode::Hardware)
                                                    >"Aktifkan Hardware Mode"</button>
                                                </div>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </GlassCard>

                            // MQTT Configuration & Verification Card
                            <GlassCard>
                                <div class="col" style="gap: 16px;">
                                    <div class="row-between">
                                        <h3 class="section-title">"Integrasi MQTT (rumqttc)"</h3>
                                        <StatusBadge
                                            variant=if mqtt.verified { "success" } else { "warning" }
                                            label=if mqtt.verified { "Terverifikasi".to_string() } else { "Belum Diverifikasi".to_string() }
                                        />
                                    </div>

                                    <div class="glass-subpanel col" style="gap: 8px;">
                                        <div class="row-between text-sm">
                                            <span class="muted">"Broker Host"</span>
                                            <span class="font-mono">{format!("{}:{}", mqtt.broker_host, mqtt.broker_port)}</span>
                                        </div>
                                        <div class="row-between text-sm">
                                            <span class="muted">"Client ID"</span>
                                            <span class="font-mono">{mqtt.client_id}</span>
                                        </div>
                                        <div class="row-between text-sm">
                                            <span class="muted">"Topic Prefix"</span>
                                            <span class="font-mono">{mqtt.topic_prefix}</span>
                                        </div>
                                        <div class="row-between text-sm">
                                            <span class="muted">"Kredensial Env"</span>
                                            <span>{if mqtt.credentials_configured { "Terkonfigurasi di Server" } else { "Anonim / Belum diset" }}</span>
                                        </div>
                                    </div>

                                    <div class="safety-banner">
                                        <Icon name="lock" size=18 />
                                        <span>{mqtt.notice}</span>
                                    </div>

                                    <div class="row-between row-wrap">
                                        <span class="text-xs muted">
                                            "Hardware Mode hanya dapat aktif setelah uji koneksi broker berhasil."
                                        </span>
                                        <button
                                            class="btn btn-primary btn-sm"
                                            type="button"
                                            disabled=move || testing_mqtt.get()
                                            on:click=on_test_mqtt
                                        >
                                            {move || if testing_mqtt.get() { "Menguji Broker..." } else { "Uji Koneksi MQTT" }}
                                        </button>
                                    </div>
                                </div>
                            </GlassCard>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
