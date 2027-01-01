use crate::components::thingspeak::ThingSpeakPanel;
use leptos::prelude::*;

#[component]
pub fn MonitoringPage() -> impl IntoView {
    view! {
        <div class="col page-transition" style="gap: 24px;">
            <div class="page-header">
                <div>
                    <h1 class="page-title">"Monitoring"</h1>
                    <p class="page-subtitle">
                        "Sensor ESP32 dan riwayat channel ThingSpeak dalam WIB."
                    </p>
                </div>
            </div>
            <ThingSpeakPanel with_analytics=true />
        </div>
    }
}
