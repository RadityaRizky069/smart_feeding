use crate::{app::AppState, device::DeviceAdapter};
use aquasense_shared::{ManualFeedRequest, WsEvent};
use chrono::{Datelike, Duration, Utc, Weekday};

fn weekday_id(wd: Weekday) -> &'static str {
    match wd {
        Weekday::Mon => "Sen",
        Weekday::Tue => "Sel",
        Weekday::Wed => "Rab",
        Weekday::Thu => "Kam",
        Weekday::Fri => "Jum",
        Weekday::Sat => "Sab",
        Weekday::Sun => "Min",
    }
}

pub fn spawn_background_loops(state: AppState) {
    if let Some(db) = state.local.clone() {
        let adapter = state.thingspeak.clone();
        let cache = state.clone();
        tokio::spawn(async move {
            let mut backfilled = false;
            loop {
                match db.sync(&adapter).await {
                    Ok(n) if n > 0 => {
                        tracing::info!(n, "Riwayat ThingSpeak tersimpan di SQLite");
                        cache.history.clear().await;
                    }
                    Err(e) => tracing::warn!(%e, "Sinkronisasi SQLite akan dicoba kembali"),
                    _ => {}
                }
                if !backfilled {
                    match db.backfill(&adapter, Utc::now() - Duration::days(30)).await {
                        Ok(n) => {
                            backfilled = true;
                            if n > 0 {
                                tracing::info!(n, "Backfill 30 hari tersimpan di SQLite");
                            }
                            cache.history.clear().await;
                            cache.summary.clear().await;
                        }
                        Err(e) => {
                            tracing::warn!(%e, "Backfill 30 hari gagal, dicoba lagi saat sinkronisasi berikutnya")
                        }
                    }
                }
                tokio::time::sleep(std::time::Duration::from_secs(120)).await;
            }
        });
    }
    let cloud = state.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(
            cloud.config.thingspeak.poll_interval_secs,
        ));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            poll_thingspeak(&cloud).await;
        }
    });
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(std::time::Duration::from_secs(10));
        loop {
            timer.tick().await;
            let local = Utc::now() + Duration::hours(7);
            let hhmm = local.format("%H:%M").to_string();
            let day = weekday_id(local.weekday());
            let schedules = {
                let prefs = state.prefs.read().await;
                if !prefs.settings.auto_feeding_enabled {
                    continue;
                }
                prefs.schedules.clone()
            };
            for item in schedules {
                if !item.enabled
                    || item.time_hhmm != hhmm
                    || !(item.days.is_empty() || item.days.iter().any(|d| d == day))
                    || item
                        .last_triggered_at
                        .is_some_and(|t| Utc::now() - t < Duration::seconds(90))
                {
                    continue;
                }
                let cmd = ManualFeedRequest {
                    command_id: format!("sched-{}-{}", item.id, local.format("%Y%m%d%H%M")),
                    portion_size: item.portion_size.clone(),
                    portion_grams: item.portion_grams,
                };
                if let Err(e) = state.feed(cmd, Some(&item)).await {
                    tracing::warn!(%e,"Pakan terjadwal dilewati");
                }
            }
        }
    });
}

pub async fn poll_thingspeak(state: &AppState) {
    let reading = match state.thingspeak.read_telemetry().await {
        Ok(sample) if state.thingspeak.observe(&sample).await => Some(sample),
        Ok(_) => None,
        Err(e) => {
            tracing::warn!(%e,"Gagal membaca sensor ThingSpeak");
            None
        }
    };
    let device = state.device().await;
    let online = device.connection_status == "online";
    let changed = {
        let mut rt = state.runtime.write().await;
        let changed = rt.online != online;
        rt.online = online;
        changed
    };
    if changed || reading.is_some() {
        state.ws_hub.broadcast(WsEvent::DeviceStatus(device));
    }
    if let Some(sample) = reading {
        state
            .ws_hub
            .broadcast(WsEvent::SensorUpdate(sample.clone()));
        state.archive(std::slice::from_ref(&sample)).await;
        if online {
            state.evaluate_sensor_alerts(&sample).await;
        }
    }
}
