use crate::state::AppStore;
use aquasense_shared::WsEvent;
use futures::StreamExt;
use gloo_net::websocket::{futures::WebSocket, Message};
use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;

fn ws_url() -> String {
    let Some(win) = web_sys::window() else {
        return "ws://127.0.0.1:8080/ws".to_string();
    };
    let loc = win.location();
    let protocol = loc.protocol().unwrap_or_else(|_| "http:".to_string());
    let host = loc.host().unwrap_or_else(|_| "127.0.0.1:8080".to_string());
    let ws_proto = if protocol == "https:" { "wss:" } else { "ws:" };
    format!("{}//{}/ws", ws_proto, host)
}

/// Membuka koneksi WebSocket real-time dengan reconnect otomatis & pemantau data stale.
pub fn start_realtime_client(store: AppStore) {
    // 1. Stale data monitor (menandai data lama jika > 15 detik tidak menerima pembaruan)
    spawn_local(async move {
        loop {
            TimeoutFuture::new(3000).await;
            let now = js_sys::Date::now();
            let last = store.last_sensor_rx_ms.get_untracked();
            let connected = store.ws_connected.get_untracked();
            if !connected || (now - last) > 15_000.0 {
                store.data_stale.set(true);
            }
        }
    });

    // 2. WebSocket reconnect loop
    spawn_local(async move {
        let mut backoff_ms: u32 = 1500;
        loop {
            let url = ws_url();
            match WebSocket::open(&url) {
                Ok(mut ws) => {
                    store.ws_connected.set(true);
                    backoff_ms = 1500;

                    while let Some(msg) = ws.next().await {
                        match msg {
                            Ok(Message::Text(text)) => {
                                if let Ok(event) = serde_json::from_str::<WsEvent>(&text) {
                                    handle_event(store, event);
                                }
                            }
                            Ok(Message::Bytes(_)) => {}
                            Err(_) => break,
                        }
                    }

                    store.ws_connected.set(false);
                    store.data_stale.set(true);
                }
                Err(_) => {
                    store.ws_connected.set(false);
                    store.data_stale.set(true);
                }
            }

            TimeoutFuture::new(backoff_ms).await;
            backoff_ms = (backoff_ms * 2).min(8000);
        }
    });
}

fn handle_event(store: AppStore, event: WsEvent) {
    match event {
        WsEvent::SensorUpdate(reading) => {
            store.last_sensor_rx_ms.set(js_sys::Date::now());
            store.data_stale.set(false);
            store.latest_sensor.set(Some(reading.clone()));
            store.water_change.update(|wc| {
                if let Some(w) = wc {
                    w.current_water_level = reading.water_level;
                }
            });
        }
        WsEvent::DeviceStatus(device) => {
            store.device.set(Some(device));
        }
        WsEvent::FeedingStatus {
            run_state,
            is_simulated,
            message,
            today_count,
            last_feeding,
        } => {
            store.feeding.update(|opt| {
                if let Some(f) = opt {
                    f.run_state = run_state;
                    f.is_simulated = is_simulated;
                    f.today_count = today_count;
                    if let Some(ref lf) = last_feeding {
                        f.last_feeding = Some(lf.clone());
                        f.recent_logs.insert(0, lf.clone());
                        f.recent_logs.truncate(20);
                    }
                }
            });
            if matches!(
                run_state,
                aquasense_shared::FeedingRunState::Completed
                    | aquasense_shared::FeedingRunState::Failed
            ) {
                let kind = if run_state == aquasense_shared::FeedingRunState::Completed {
                    "success"
                } else {
                    "danger"
                };
                store.push_toast(kind, "Status Feeder", message);
            }
        }
        WsEvent::WaterChangeStatus {
            state,
            progress_percent,
            current_water_level,
            target_water_level,
            drain_pump_active,
            fill_pump_active,
            is_simulated,
            message,
        } => {
            store.water_change.update(|opt| {
                if let Some(w) = opt {
                    w.state = state;
                    w.progress_percent = progress_percent;
                    w.current_water_level = current_water_level;
                    w.target_water_level = target_water_level;
                    w.drain_pump_active = drain_pump_active;
                    w.fill_pump_active = fill_pump_active;
                    w.is_simulated = is_simulated;
                    w.status_message = message.clone();
                }
            });
            if matches!(
                state,
                aquasense_shared::WaterChangeState::Completed
                    | aquasense_shared::WaterChangeState::Failed
                    | aquasense_shared::WaterChangeState::Stopped
            ) {
                let kind = match state {
                    aquasense_shared::WaterChangeState::Completed => "success",
                    aquasense_shared::WaterChangeState::Stopped => "warning",
                    _ => "danger",
                };
                store.push_toast(kind, "Pergantian Air", message);
                store.refresh_dashboard();
            }
        }
        WsEvent::Notification(item) => {
            store.unread_notifications.update(|c| *c += 1);
            let kind = match item.severity.as_str() {
                "critical" => "danger",
                "warning" => "warning",
                _ => "info",
            };
            store.push_toast(kind, item.title, item.message);
        }
        WsEvent::SystemAlert {
            severity,
            title,
            message,
            ..
        } => {
            let kind = if severity == "critical" {
                "danger"
            } else {
                "warning"
            };
            store.push_toast(kind, title, message);
        }
    }
}
