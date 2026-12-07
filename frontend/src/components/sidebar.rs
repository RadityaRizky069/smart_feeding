use crate::components::icons::{BrandLogo, Icon};
use crate::state::AppStore;
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

#[component]
pub fn Sidebar() -> impl IntoView {
    let store = use_context::<AppStore>().expect("AppStore");
    let location = use_location();

    // Simplified 7-item navigation per AquaSense V5 specification
    let nav_items: Vec<(&'static str, &'static str, &'static str)> = vec![
        ("/", "Overview", "overview"),
        ("/monitoring", "Monitoring", "monitoring"),
        ("/feeding", "Feeding", "feeding"),
        ("/water-management", "Water", "water"),
        ("/schedules", "Schedules", "schedules"),
        ("/logs", "History", "logs"),
        ("/settings", "Settings", "settings"),
    ];

    let close_drawer = move || store.sidebar_open.set(false);

    view! {
        <div
            class=move || if store.sidebar_open.get() { "sidebar-backdrop open" } else { "sidebar-backdrop" }
            on:click=move |_| close_drawer()
        ></div>

        <aside class=move || if store.sidebar_open.get() { "sidebar open" } else { "sidebar" }>
            <div class="sidebar-brand">
                <div class="brand-mark">
                    <BrandLogo />
                </div>
                <span class="brand-name">"AquaSense"</span>
            </div>

            <nav class="sidebar-nav" aria-label="Navigasi Utama">
                {nav_items.into_iter().map(|(href, label, icon)| {
                    view! {
                        <A
                            href=href
                            attr:class=move || {
                                let p = location.pathname.get();
                                let active = if href == "/" { p == "/" } else { p.starts_with(href) };
                                if active { "nav-item active" } else { "nav-item" }
                            }
                            attr:aria-current=move || {
                                let p = location.pathname.get();
                                let active = if href == "/" { p == "/" } else { p.starts_with(href) };
                                if active { Some("page") } else { None }
                            }
                            on:click=move |_| close_drawer()
                        >
                            <Icon name=icon size=18 />
                            <span>{label}</span>
                        </A>
                    }
                }).collect_view()}
            </nav>

            <div class="sidebar-footer">
                <A href="/devices" attr:class="sidebar-device-link" on:click=move |_| close_drawer()>
                    <span>
                        {move || store.device.get().map(|d| d.name).unwrap_or_else(|| "Perangkat IoT".to_string())}
                    </span>
                    {move || {
                        let online = store.device.get().map(|d| d.connection_status == "online").unwrap_or(false);
                        let col = if online { "color: var(--success);" } else { "color: var(--danger);" };
                        view! { <span class="pulse-dot" style=col aria-label=if online { "Online" } else { "Offline" }></span> }
                    }}
                </A>
            </div>
        </aside>
    }
}
