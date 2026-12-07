use crate::app::AppState;
use aquasense_shared::WsEvent;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct WsHub {
    tx: broadcast::Sender<WsEvent>,
}

impl WsHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(256);
        Self { tx }
    }

    pub fn broadcast(&self, event: WsEvent) {
        let _ = self.tx.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<WsEvent> {
        self.tx.subscribe()
    }
}

pub async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.ws_hub.subscribe();

    // Send initial snapshot immediately upon connect
    if let Ok(device) = crate::models::get_primary_device(&state.pool).await {
        if let Ok(json) = serde_json::to_string(&WsEvent::DeviceStatus(device.clone())) {
            let _ = sender.send(Message::Text(json.into())).await;
        }
        if let Ok(Some(sensor)) = crate::models::get_latest_sensor(&state.pool, &device.id).await {
            if let Ok(json) = serde_json::to_string(&WsEvent::SensorUpdate(sensor)) {
                let _ = sender.send(Message::Text(json.into())).await;
            }
        }
    }

    let wc_snap = state.water_change.snapshot(&state.pool).await;
    if let Ok(wc) = wc_snap {
        let ev = WsEvent::WaterChangeStatus {
            state: wc.state,
            progress_percent: wc.progress_percent,
            current_water_level: wc.current_water_level,
            target_water_level: wc.target_water_level,
            drain_pump_active: wc.drain_pump_active,
            fill_pump_active: wc.fill_pump_active,
            is_simulated: wc.is_simulated,
            message: wc.status_message,
        };
        if let Ok(json) = serde_json::to_string(&ev) {
            let _ = sender.send(Message::Text(json.into())).await;
        }
    }

    let send_task = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(event) => {
                    if let Ok(payload) = serde_json::to_string(&event) {
                        if sender.send(Message::Text(payload.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    let recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if matches!(msg, Message::Close(_)) {
                break;
            }
        }
    });

    tokio::select! {
        _ = send_task => {},
        _ = recv_task => {},
    }
}
