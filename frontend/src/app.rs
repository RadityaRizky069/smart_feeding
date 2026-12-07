use crate::components::modal::AuthModal;
use crate::components::navbar::TopNavbar;
use crate::components::sidebar::Sidebar;
use crate::components::toast::ToastStack;
use crate::pages::{
    activity_logs::ActivityLogsPage, devices::DevicesPage, feeding::FeedingPage,
    monitoring::MonitoringPage, notifications::NotificationsPage, overview::OverviewPage,
    schedules::SchedulesPage, settings::SettingsPage, water_management::WaterManagementPage,
};
use crate::state::AppStore;
use crate::ws::start_realtime_client;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos_router::components::{Route, Router, Routes};
use leptos_router::path;

#[component]
pub fn App() -> impl IntoView {
    let store = AppStore::new();
    provide_context(store);

    Effect::new(move |_| {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(el) = doc.get_element_by_id("app-boot") {
                el.remove();
            }
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("data-ready", "1");
            }
        }

        store.refresh_dashboard();
        start_realtime_client(store);

        let token = store.auth_token.get_untracked();
        spawn_local(async move {
            if let Ok(st) = crate::api::fetch_auth_status(token.as_deref()).await {
                store.demo_auth_enabled.set(st.demo_auth_enabled);
                if st.authenticated {
                    store.auth_user.set(st.user);
                } else {
                    store.clear_session();
                }
            }
        });
    });

    view! {
        <Router>
            <a class="skip-link" href="#main-content">"Lewati ke konten utama"</a>

            // Neutral graphite, charcoal, and sunlit silver optical light field behind clear Liquid Glass
            <div class="ambient-backdrop" aria-hidden="true">
                <svg class="ambient-scene-svg" viewBox="0 0 1600 1000" preserveAspectRatio="xMidYMid slice">
                    <defs>
                        <radialGradient id="silverGlowA" cx="20%" cy="8%" r="54%">
                            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.22"/>
                            <stop offset="48%" stop-color="#C8CACD" stop-opacity="0.07"/>
                            <stop offset="100%" stop-color="#111316" stop-opacity="0"/>
                        </radialGradient>
                        <radialGradient id="silverGlowB" cx="82%" cy="18%" r="48%">
                            <stop offset="0%" stop-color="#F2F0EC" stop-opacity="0.16"/>
                            <stop offset="52%" stop-color="#9A9D9F" stop-opacity="0.05"/>
                            <stop offset="100%" stop-color="#111316" stop-opacity="0"/>
                        </radialGradient>
                        <linearGradient id="neutralBeam" x1="0" y1="0" x2="0.18" y2="1">
                            <stop offset="0%" stop-color="#FFFFFF" stop-opacity="0.16"/>
                            <stop offset="52%" stop-color="#DCDEDF" stop-opacity="0.05"/>
                            <stop offset="100%" stop-color="#FFFFFF" stop-opacity="0"/>
                        </linearGradient>
                        <filter id="neutralSoft" x="-10%" y="-10%" width="120%" height="120%">
                            <feGaussianBlur stdDeviation="4"/>
                        </filter>
                    </defs>

                    <rect width="1600" height="1000" fill="url(#silverGlowA)"/>
                    <rect width="1600" height="1000" fill="url(#silverGlowB)"/>

                    // Diagonal neutral optical light shafts for real glass refraction visibility
                    <g filter="url(#neutralSoft)">
                        <polygon points="140,-20 380,-20 640,1020 290,1020" fill="url(#neutralBeam)"/>
                        <polygon points="640,-20 840,-20 1080,1020 790,1020" fill="url(#neutralBeam)" opacity="0.72"/>
                        <polygon points="1120,-20 1360,-20 1540,1020 1190,1020" fill="url(#neutralBeam)" opacity="0.62"/>
                    </g>

                    // Delicate neutral water-light refraction ribbons visible through blurred glass panels
                    <g fill="none" stroke="#FFFFFF" stroke-linecap="round" opacity="0.11" filter="url(#neutralSoft)">
                        <path d="M-60,180 Q260,115 580,185 T1220,155 T1680,195" stroke-width="14"/>
                        <path d="M-40,420 Q340,355 700,435 T1360,385 T1680,445" stroke-width="10" opacity="0.7"/>
                        <path d="M-60,720 Q360,660 780,740 T1440,680 T1680,745" stroke-width="12" opacity="0.55"/>
                    </g>

                    // Soft silver bokeh spots catching refracted glass edges
                    <g fill="#FFFFFF" filter="url(#neutralSoft)">
                        <circle cx="290" cy="220" r="32" opacity="0.11"/>
                        <circle cx="540" cy="140" r="20" opacity="0.15"/>
                        <circle cx="960" cy="250" r="44" opacity="0.09"/>
                        <circle cx="1240" cy="185" r="26" opacity="0.13"/>
                        <circle cx="1120" cy="540" r="36" opacity="0.08"/>
                        <circle cx="380" cy="680" r="30" opacity="0.09"/>
                    </g>
                </svg>
            </div>

            <div class="app-shell">
                <Sidebar />

                <div class="main-viewport">
                    <TopNavbar />

                    <main id="main-content" class="page-container">
                        {move || store.load_error.get().map(|err| view! {
                            <div class="stale-banner">
                                <span>{format!("Gagal memuat data dari server: {}", err)}</span>
                                <button class="btn btn-sm" type="button" on:click=move |_| store.refresh_dashboard()>
                                    "Muat Ulang"
                                </button>
                            </div>
                        })}

                        <Routes fallback=|| view! { <OverviewPage /> }>
                            <Route path=path!("/") view=OverviewPage />
                            <Route path=path!("/monitoring") view=MonitoringPage />
                            <Route path=path!("/feeding") view=FeedingPage />
                            <Route path=path!("/water-management") view=WaterManagementPage />
                            <Route path=path!("/schedules") view=SchedulesPage />
                            <Route path=path!("/logs") view=ActivityLogsPage />
                            <Route path=path!("/notifications") view=NotificationsPage />
                            <Route path=path!("/devices") view=DevicesPage />
                            <Route path=path!("/settings") view=SettingsPage />
                        </Routes>
                    </main>
                </div>
            </div>

            <AuthModal />
            <ToastStack />
        </Router>
    }
}
