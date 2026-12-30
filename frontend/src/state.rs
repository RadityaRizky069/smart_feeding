use aquasense_shared::{
    AquascapeObject, DashboardResponse, DeviceInfo, FeedingStatusResponse, SensorReading,
    SystemSettings, UserProfile, WaterChangeLiveStatus,
};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use uuid::Uuid;

pub const TOKEN_STORAGE_KEY: &str = "aquasense_auth_token";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastMessage {
    pub id: String,
    pub kind: String, // success | warning | danger | info
    pub title: String,
    pub message: String,
}

#[derive(Clone, Copy)]
pub struct AppStore {
    pub dashboard: RwSignal<Option<DashboardResponse>>,
    pub latest_sensor: RwSignal<Option<SensorReading>>,
    pub recent_sensors: RwSignal<Vec<SensorReading>>,
    pub device: RwSignal<Option<DeviceInfo>>,
    pub settings: RwSignal<Option<SystemSettings>>,
    pub feeding: RwSignal<Option<FeedingStatusResponse>>,
    pub water_change: RwSignal<Option<WaterChangeLiveStatus>>,
    pub unread_notifications: RwSignal<i64>,
    pub ws_connected: RwSignal<bool>,
    pub data_stale: RwSignal<bool>,
    pub last_sensor_rx_ms: RwSignal<f64>,
    pub auth_token: RwSignal<Option<String>>,
    pub auth_user: RwSignal<Option<UserProfile>>,
    pub demo_auth_enabled: RwSignal<bool>,
    pub show_auth_modal: RwSignal<bool>,
    pub sidebar_open: RwSignal<bool>,
    pub toasts: RwSignal<Vec<ToastMessage>>,
    pub loading_initial: RwSignal<bool>,
    pub load_error: RwSignal<Option<String>>,
    pub aquascape_objects: RwSignal<Vec<AquascapeObject>>,
    pub aquascape_loaded: RwSignal<bool>,
}

impl AppStore {
    pub fn new() -> Self {
        let saved_token = read_storage_token();
        Self {
            dashboard: RwSignal::new(None),
            latest_sensor: RwSignal::new(None),
            recent_sensors: RwSignal::new(Vec::new()),
            device: RwSignal::new(None),
            settings: RwSignal::new(None),
            feeding: RwSignal::new(None),
            water_change: RwSignal::new(None),
            unread_notifications: RwSignal::new(0),
            ws_connected: RwSignal::new(false),
            data_stale: RwSignal::new(false),
            last_sensor_rx_ms: RwSignal::new(js_sys::Date::now()),
            auth_token: RwSignal::new(saved_token),
            auth_user: RwSignal::new(None),
            demo_auth_enabled: RwSignal::new(true),
            show_auth_modal: RwSignal::new(false),
            sidebar_open: RwSignal::new(false),
            toasts: RwSignal::new(Vec::new()),
            loading_initial: RwSignal::new(true),
            load_error: RwSignal::new(None),
            aquascape_objects: RwSignal::new(Vec::new()),
            aquascape_loaded: RwSignal::new(false),
        }
    }

    pub fn push_toast(&self, kind: &str, title: impl Into<String>, message: impl Into<String>) {
        let id = Uuid::new_v4().to_string();
        let item = ToastMessage {
            id: id.clone(),
            kind: kind.to_string(),
            title: title.into(),
            message: message.into(),
        };
        let toasts = self.toasts;
        toasts.update(|list| {
            list.push(item);
            if list.len() > 4 {
                list.remove(0);
            }
        });
        spawn_local(async move {
            TimeoutFuture::new(4500).await;
            toasts.update(|list| list.retain(|t| t.id != id));
        });
    }

    pub fn dismiss_toast(&self, id: &str) {
        let target = id.to_string();
        self.toasts.update(|list| list.retain(|t| t.id != target));
    }

    pub fn set_session(&self, token: String, user: UserProfile) {
        save_storage_token(Some(&token));
        self.auth_token.set(Some(token));
        self.auth_user.set(Some(user));
        self.show_auth_modal.set(false);
    }

    pub fn clear_session(&self) {
        save_storage_token(None);
        self.auth_token.set(None);
        self.auth_user.set(None);
    }

    pub fn apply_sensor(&self, reading: Option<SensorReading>) -> bool {
        if let Some(next) = &reading {
            // A slow REST snapshot or reconnect must not roll back a newer WS sample.
            if self.latest_sensor.with_untracked(|current| {
                current.as_ref().is_some_and(|old| {
                    old.id == next.id || (old.recorded_at, old.id) >= (next.recorded_at, next.id)
                })
            }) {
                return false;
            }
            self.recent_sensors.update(|rows| {
                if rows.len() == 48 {
                    rows.remove(0);
                }
                rows.push(next.clone());
            });
        } else {
            self.recent_sensors.update(Vec::clear);
        }
        let now = js_sys::Date::now();
        let received = reading.as_ref().map(|s| {
            if s.thingspeak_entry_id.is_some() {
                s.recorded_at.timestamp_millis() as f64
            } else {
                now
            }
        });
        self.last_sensor_rx_ms.set(received.unwrap_or_default());
        self.data_stale
            .set(received.is_none_or(|t| now - t > 60_000.0));
        self.latest_sensor.set(reading);
        true
    }

    pub fn apply_dashboard(&self, d: DashboardResponse) {
        apply_appearance(&d.settings.theme, d.settings.reduce_motion);
        self.device.set(Some(d.device.clone()));
        self.settings.set(Some(d.settings.clone()));
        if d.latest_sensor.is_some() || self.latest_sensor.get_untracked().is_none() {
            self.apply_sensor(d.latest_sensor.clone());
        }
        self.feeding.set(Some(d.feeding.clone()));
        self.water_change.set(Some(d.water_change.clone()));
        self.unread_notifications.set(d.unread_notifications);
        self.dashboard.set(Some(d));
        self.loading_initial.set(false);
        self.load_error.set(None);
    }

    pub fn refresh_dashboard(&self) {
        let store = *self;
        spawn_local(async move {
            match crate::api::fetch_dashboard().await {
                Ok(d) => store.apply_dashboard(d),
                Err(e) => {
                    store.loading_initial.set(false);
                    store.load_error.set(Some(e));
                }
            }
        });
        if !store.aquascape_loaded.get_untracked() {
            store.refresh_aquascape();
        }
    }

    pub fn refresh_aquascape(&self) {
        let store = *self;
        spawn_local(async move {
            if let Ok(layout) = crate::api::fetch_aquascape().await {
                store.aquascape_objects.set(layout.objects);
                store.aquascape_loaded.set(true);
            }
        });
    }

    pub fn require_auth_or_prompt(&self) -> Option<String> {
        match self.auth_token.get_untracked() {
            Some(t) if !t.is_empty() => Some(t),
            _ => {
                self.show_auth_modal.set(true);
                self.push_toast(
                    "warning",
                    "Autentikasi Diperlukan",
                    "Silakan masuk terlebih dahulu untuk mengontrol perangkat atau mengubah pengaturan.",
                );
                None
            }
        }
    }
}

pub fn apply_appearance(theme: &str, reduce_motion: bool) {
    if let Some(window) = web_sys::window() {
        if let Some(doc) = window.document() {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("data-theme", theme);
                let _ = root.set_attribute(
                    "data-reduce-motion",
                    if reduce_motion { "true" } else { "false" },
                );
            }
        }
    }
}

fn read_storage_token() -> Option<String> {
    web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(TOKEN_STORAGE_KEY).ok().flatten())
        .filter(|s| !s.trim().is_empty())
}

fn save_storage_token(token: Option<&str>) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        match token {
            Some(t) => {
                let _ = storage.set_item(TOKEN_STORAGE_KEY, t);
            }
            None => {
                let _ = storage.remove_item(TOKEN_STORAGE_KEY);
            }
        }
    }
}
