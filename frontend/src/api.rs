use aquasense_shared::{
    ActivityLogItem, ApiErrorBody, AquascapeLayoutResponse, AuthStatusResponse, CommandResponse,
    DashboardResponse, DeviceInfo, DevicesResponse, FeedingSchedule, FeedingStatusResponse,
    LoginRequest, LoginResponse, ManualFeedRequest, MqttTestResponse, NotificationsResponse,
    SaveAquascapeRequest, SensorHistoryResponse, StartWaterChangeRequest, StopWaterChangeRequest,
    SwitchModeRequest, SystemSettings, ToggleAutomationRequest, UpdateSettingsRequest,
    UpsertFeedingScheduleRequest, UpsertWaterChangeScheduleRequest, WaterChangeLiveStatus,
    WaterChangeSchedule,
};
use gloo_net::http::{Request, Response};
use serde::{de::DeserializeOwned, Serialize};

async fn parse_response<T: DeserializeOwned>(resp: Response) -> Result<T, String> {
    let ok = resp.ok();
    let status = resp.status();
    let text = resp
        .text()
        .await
        .map_err(|e| format!("Gagal membaca respons server: {}", e))?;

    if !ok {
        if let Ok(err_body) = serde_json::from_str::<ApiErrorBody>(&text) {
            return Err(err_body.error);
        }
        return Err(format!("Permintaan gagal (HTTP {}): {}", status, text));
    }

    serde_json::from_str::<T>(&text).map_err(|e| format!("Gagal memproses JSON respons: {}", e))
}

async fn get_json<T: DeserializeOwned>(url: &str, token: Option<&str>) -> Result<T, String> {
    let mut req = Request::get(url);
    if let Some(t) = token {
        req = req.header("Authorization", &format!("Bearer {}", t));
    }
    let resp = req
        .send()
        .await
        .map_err(|e| format!("Koneksi ke server gagal: {}", e))?;
    parse_response(resp).await
}

async fn send_json<B: Serialize, T: DeserializeOwned>(
    method: &str,
    url: &str,
    body: &B,
    token: Option<&str>,
) -> Result<T, String> {
    let mut builder = match method {
        "PUT" => Request::put(url),
        "DELETE" => Request::delete(url),
        _ => Request::post(url),
    };
    if let Some(t) = token {
        builder = builder.header("Authorization", &format!("Bearer {}", t));
    }
    let req = builder
        .json(body)
        .map_err(|e| format!("Gagal menyusun payload permintaan: {}", e))?;
    let resp = req
        .send()
        .await
        .map_err(|e| format!("Koneksi ke server gagal: {}", e))?;
    parse_response(resp).await
}

async fn empty_mut_req<T: DeserializeOwned>(
    method: &str,
    url: &str,
    token: Option<&str>,
) -> Result<T, String> {
    let mut builder = match method {
        "PUT" => Request::put(url),
        "DELETE" => Request::delete(url),
        _ => Request::post(url),
    };
    if let Some(t) = token {
        builder = builder.header("Authorization", &format!("Bearer {}", t));
    }
    let resp = builder
        .send()
        .await
        .map_err(|e| format!("Koneksi ke server gagal: {}", e))?;
    parse_response(resp).await
}

pub async fn fetch_auth_status(token: Option<&str>) -> Result<AuthStatusResponse, String> {
    get_json("/api/auth/status", token).await
}

pub async fn login(username: String, password: String) -> Result<LoginResponse, String> {
    send_json(
        "POST",
        "/api/auth/login",
        &LoginRequest { username, password },
        None,
    )
    .await
}

pub async fn demo_login() -> Result<LoginResponse, String> {
    empty_mut_req("POST", "/api/auth/demo", None).await
}

pub async fn logout(token: &str) -> Result<(), String> {
    let _: serde_json::Value = empty_mut_req("POST", "/api/auth/logout", Some(token)).await?;
    Ok(())
}

pub async fn fetch_dashboard() -> Result<DashboardResponse, String> {
    get_json("/api/dashboard", None).await
}

pub async fn fetch_sensor_history(period: &str) -> Result<SensorHistoryResponse, String> {
    get_json(&format!("/api/sensors/history?period={}", period), None).await
}

pub async fn fetch_devices() -> Result<DevicesResponse, String> {
    get_json("/api/devices", None).await
}

pub async fn test_mqtt(token: &str) -> Result<MqttTestResponse, String> {
    empty_mut_req("POST", "/api/devices/mqtt/test", Some(token)).await
}

pub async fn switch_device_mode(
    token: &str,
    req: &SwitchModeRequest,
) -> Result<DeviceInfo, String> {
    send_json("POST", "/api/devices/mode", req, Some(token)).await
}

pub async fn reset_simulator(token: &str) -> Result<CommandResponse, String> {
    empty_mut_req("POST", "/api/simulator/reset", Some(token)).await
}

pub async fn fetch_feeding_status() -> Result<FeedingStatusResponse, String> {
    get_json("/api/feeding/status", None).await
}

pub async fn fetch_feeding_schedules() -> Result<Vec<FeedingSchedule>, String> {
    get_json("/api/feeding/schedules", None).await
}

pub async fn create_feeding_schedule(
    token: &str,
    req: &UpsertFeedingScheduleRequest,
) -> Result<FeedingSchedule, String> {
    send_json("POST", "/api/feeding/schedules", req, Some(token)).await
}

pub async fn update_feeding_schedule(
    token: &str,
    id: &str,
    req: &UpsertFeedingScheduleRequest,
) -> Result<FeedingSchedule, String> {
    send_json(
        "PUT",
        &format!("/api/feeding/schedules/{}", id),
        req,
        Some(token),
    )
    .await
}

pub async fn delete_feeding_schedule(token: &str, id: &str) -> Result<(), String> {
    let _: serde_json::Value = empty_mut_req(
        "DELETE",
        &format!("/api/feeding/schedules/{}", id),
        Some(token),
    )
    .await?;
    Ok(())
}

pub async fn trigger_manual_feed(
    token: &str,
    req: &ManualFeedRequest,
) -> Result<CommandResponse, String> {
    send_json("POST", "/api/feeding/manual", req, Some(token)).await
}

pub async fn toggle_auto_feeding(
    token: &str,
    enabled: bool,
) -> Result<FeedingStatusResponse, String> {
    send_json(
        "POST",
        "/api/feeding/toggle",
        &ToggleAutomationRequest { enabled },
        Some(token),
    )
    .await
}

pub async fn fetch_water_change_status() -> Result<WaterChangeLiveStatus, String> {
    get_json("/api/water-change/status", None).await
}

pub async fn fetch_water_change_schedules() -> Result<Vec<WaterChangeSchedule>, String> {
    get_json("/api/water-change/schedules", None).await
}

pub async fn create_water_change_schedule(
    token: &str,
    req: &UpsertWaterChangeScheduleRequest,
) -> Result<WaterChangeSchedule, String> {
    send_json("POST", "/api/water-change/schedules", req, Some(token)).await
}

pub async fn update_water_change_schedule(
    token: &str,
    id: &str,
    req: &UpsertWaterChangeScheduleRequest,
) -> Result<WaterChangeSchedule, String> {
    send_json(
        "PUT",
        &format!("/api/water-change/schedules/{}", id),
        req,
        Some(token),
    )
    .await
}

pub async fn delete_water_change_schedule(token: &str, id: &str) -> Result<(), String> {
    let _: serde_json::Value = empty_mut_req(
        "DELETE",
        &format!("/api/water-change/schedules/{}", id),
        Some(token),
    )
    .await?;
    Ok(())
}

pub async fn start_water_change(
    token: &str,
    req: &StartWaterChangeRequest,
) -> Result<CommandResponse, String> {
    send_json("POST", "/api/water-change/start", req, Some(token)).await
}

pub async fn stop_water_change(
    token: &str,
    reason: Option<String>,
) -> Result<CommandResponse, String> {
    send_json(
        "POST",
        "/api/water-change/stop",
        &StopWaterChangeRequest { reason },
        Some(token),
    )
    .await
}

pub async fn toggle_auto_water_change(
    token: &str,
    enabled: bool,
) -> Result<WaterChangeLiveStatus, String> {
    send_json(
        "POST",
        "/api/water-change/toggle",
        &ToggleAutomationRequest { enabled },
        Some(token),
    )
    .await
}

pub async fn fetch_logs(
    category: &str,
    status: &str,
    date: &str,
) -> Result<Vec<ActivityLogItem>, String> {
    let mut params = Vec::new();
    if !category.is_empty() && category != "all" {
        params.push(format!("category={}", category));
    }
    if !status.is_empty() && status != "all" {
        params.push(format!("status={}", status));
    }
    if !date.is_empty() {
        params.push(format!("date={}", date));
    }
    let url = if params.is_empty() {
        "/api/logs".to_string()
    } else {
        format!("/api/logs?{}", params.join("&"))
    };
    get_json(&url, None).await
}

pub async fn fetch_notifications() -> Result<NotificationsResponse, String> {
    get_json("/api/notifications", None).await
}

pub async fn mark_notification_read(token: &str, id: &str) -> Result<(), String> {
    let _: serde_json::Value = empty_mut_req(
        "PUT",
        &format!("/api/notifications/{}/read", id),
        Some(token),
    )
    .await?;
    Ok(())
}

pub async fn mark_all_notifications_read(token: &str) -> Result<(), String> {
    let _: serde_json::Value =
        empty_mut_req("PUT", "/api/notifications/read-all", Some(token)).await?;
    Ok(())
}

pub async fn fetch_settings() -> Result<SystemSettings, String> {
    get_json("/api/settings", None).await
}

pub async fn update_settings(
    token: &str,
    req: &UpdateSettingsRequest,
) -> Result<SystemSettings, String> {
    send_json("PUT", "/api/settings", req, Some(token)).await
}

pub async fn fetch_aquascape() -> Result<AquascapeLayoutResponse, String> {
    get_json("/api/aquascape", None).await
}

pub async fn save_aquascape(
    token: &str,
    req: &SaveAquascapeRequest,
) -> Result<AquascapeLayoutResponse, String> {
    send_json("PUT", "/api/aquascape", req, Some(token)).await
}
