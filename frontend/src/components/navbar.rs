use crate::components::icons::Icon;
use crate::components::status_badge::StatusBadge;
use crate::state::AppStore;
use aquasense_shared::DeviceMode;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

fn page_title(path: &str) -> &'static str {
    match path {
        "/" => "Overview",
        "/monitoring" => "Monitoring",
        "/feeding" => "Feeding",
        "/water-management" => "Water",
        "/schedules" => "Schedules",
        "/logs" => "History",
        "/notifications" => "Notifications",
        "/devices" => "Devices",
        "/settings" => "Settings",
        _ => "Overview",
    }
}

#[component]
pub fn TopNavbar() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let location = use_location();

    let on_auth_click = move |_| {
        if let Some(token) = store.auth_token.get_untracked() {
            spawn_local(async move {
                let _ = crate::api::logout(&token).await;
                store.clear_session();
                store.push_toast(
                    "info",
                    "Sesi Berakhir",
                    "Anda telah keluar dari mode kontrol.",
                );
            });
        } else {
            store.show_auth_modal.set(true);
        }
    };

    view! {
        <header class="topbar">
            <div class="topbar-left">
                <button
                    class="mobile-menu-btn"
                    type="button"
                    aria-label="Buka menu navigasi"
                    aria-expanded=move || if store.sidebar_open.get() { "true" } else { "false" }
                    on:click=move |_| store.sidebar_open.update(|v| *v = !*v)
                >
                    <Icon name="menu" size=20 />
                </button>
                <span class="topbar-title">{move || page_title(&location.pathname.get())}</span>
            </div>

            <div class="topbar-right">
                // Connection state (links to Device Management)
                <A href="/devices" attr:aria-label="Status koneksi perangkat">
                    {move || {
                        let ws_ok = store.ws_connected.get();
                        let stale = store.data_stale.get();
                        if stale || !ws_ok {
                            view! { <StatusBadge variant="danger" label="Terputus".to_string() /> }
                        } else {
                            view! { <StatusBadge variant="success" label="Terhubung".to_string() pulse=true /> }
                        }
                    }}
                </A>

                // Single canonical Simulation / Hardware mode indicator
                <span class="topbar-hide-mobile">
                    {move || {
                        let is_sim = store
                            .device
                            .get()
                            .map(|d| d.mode == DeviceMode::Simulation)
                            .unwrap_or(true);
                        if is_sim {
                            view! { <StatusBadge variant="sim" label="Simulasi".to_string() /> }
                        } else {
                            view! { <StatusBadge variant="neutral" label="Hardware".to_string() /> }
                        }
                    }}
                </span>

                // Notifications
                <A href="/notifications" attr:class="icon-btn" attr:aria-label="Notifikasi">
                    <Icon name="bell" size=18 />
                    {move || {
                        let c = store.unread_notifications.get();
                        (c > 0).then(|| view! { <span class="counter-dot">{c}</span> })
                    }}
                </A>

                // User control
                <button
                    class="avatar-pill"
                    type="button"
                    on:click=on_auth_click
                    aria-label=move || if store.auth_user.get().is_some() { "Keluar sesi kontrol" } else { "Masuk kontrol perangkat" }
                >
                    <span class="avatar-circle">
                        {move || {
                            store
                                .auth_user
                                .get()
                                .map(|u| u.display_name.chars().next().unwrap_or('A').to_string())
                                .unwrap_or_else(|| "K".to_string())
                        }}
                    </span>
                    <span class="topbar-hide-mobile">
                        {move || if store.auth_user.get().is_some() { "Keluar" } else { "Masuk" }}
                    </span>
                </button>
            </div>
        </header>
    }
}
