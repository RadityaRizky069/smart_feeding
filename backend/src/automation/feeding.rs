use crate::{
    app::AppState,
    automation::safety::{validate_feeding_command, FeedingSafetyInput},
    device::{
        thingspeak::{RateLimit, WRITE_INTERVAL},
        DeviceAdapter,
    },
    error::{AppError, AppResult},
    models::Preferences,
    DEFAULT_DEVICE_ID,
};
use aquasense_shared::*;
use chrono::{DateTime, Duration, Utc};
use uuid::Uuid;

fn count(p: &Preferences, now: DateTime<Utc>) -> i64 {
    let day = |t: DateTime<Utc>| (t + Duration::hours(7)).date_naive();
    if p.last_feed.is_some_and(|t| day(t) == day(now)) {
        p.daily_count
    } else {
        0
    }
}

fn wait(p: &Preferences, now: DateTime<Utc>) -> i64 {
    let remaining = |time: Option<DateTime<Utc>>, secs: i64| {
        time.map_or(0, |t| (secs - (now - t).num_seconds()).max(0))
    };
    remaining(p.last_attempt, WRITE_INTERVAL as i64).max(remaining(
        p.last_feed,
        p.settings.feeding_cooldown_secs as i64,
    ))
}

impl AppState {
    pub async fn feeding_status(&self) -> FeedingStatusResponse {
        let online = self.thingspeak.health().await.online;
        let prefs = self.prefs.read().await;
        let logs = self.runtime.read().await.feeding_logs.clone();
        let busy = self.automation_gate.try_lock().is_err();
        let now = Utc::now();
        let hhmm = (now + Duration::hours(7)).format("%H:%M").to_string();
        let next_schedule = prefs
            .schedules
            .iter()
            .filter(|s| s.enabled)
            .min_by_key(|s| (s.time_hhmm <= hhmm, s.time_hhmm.as_str()))
            .cloned();
        FeedingStatusResponse {
            auto_enabled: prefs.settings.auto_feeding_enabled,
            run_state: if busy {
                FeedingRunState::Feeding
            } else {
                FeedingRunState::Idle
            },
            feeder_device_status: if !online {
                "Offline"
            } else if busy {
                "Mengirim"
            } else {
                "Siap"
            }
            .into(),
            is_simulated: false,
            today_count: count(&prefs, now),
            max_per_day: prefs.settings.max_feedings_per_day,
            cooldown_remaining_secs: wait(&prefs, now),
            last_feeding: logs.first().cloned(),
            next_schedule,
            recent_logs: logs,
        }
    }

    pub async fn feed(
        &self,
        req: ManualFeedRequest,
        schedule: Option<&FeedingSchedule>,
    ) -> AppResult<CommandResponse> {
        let _guard = self
            .automation_gate
            .try_lock()
            .map_err(|_| AppError::Conflict("Perintah pakan masih berjalan.".into()))?;
        let id = req.command_id.trim().to_string();
        if id.is_empty() || id.len() > 128 {
            return Err(AppError::BadRequest("ID perintah tidak valid.".into()));
        }
        let health = self.thingspeak.health().await;
        let now = Utc::now();
        // Reserve the command before network I/O. A restart must not repeat an uncertain delivery.
        let (before, old_time, old_count) = self
            .prefs
            .update(|p| {
                if p.recent_commands.contains(&id) {
                    return Err(AppError::Conflict(
                        "ID perintah ini sudah digunakan.".into(),
                    ));
                }
                let before = count(p, now);
                if let Some(t) = p.last_attempt {
                    let elapsed = (now - t).num_seconds().max(0) as u64;
                    if elapsed < WRITE_INTERVAL {
                        return Err(AppError::RateLimited(
                            RateLimit(WRITE_INTERVAL - elapsed).to_string(),
                        ));
                    }
                }
                validate_feeding_command(&FeedingSafetyInput {
                    device_online: health.online,
                    feeder_ready: health.feeder_ready,
                    current_feeding_state: FeedingRunState::Idle,
                    water_change_state: WaterChangeState::Idle,
                    today_count: before,
                    max_per_day: p.settings.max_feedings_per_day,
                    seconds_since_last_feed: p.last_feed.map(|t| (now - t).num_seconds()),
                    cooldown_secs: p.settings.feeding_cooldown_secs,
                    portion_grams: req.portion_grams,
                })
                .map_err(AppError::SafetyViolation)?;
                if let Some(expected) = schedule {
                    if !p.settings.auto_feeding_enabled {
                        return Err(AppError::Conflict("Jadwal pakan nonaktif.".into()));
                    }
                    let item = p
                        .schedules
                        .iter_mut()
                        .find(|s| {
                            s.id == expected.id
                                && s.enabled
                                && s.time_hhmm == expected.time_hhmm
                                && s.days == expected.days
                                && s.portion_size == expected.portion_size
                                && s.portion_grams == expected.portion_grams
                        })
                        .ok_or_else(|| AppError::Conflict("Jadwal sudah berubah.".into()))?;
                    item.last_triggered_at = Some(now);
                }
                let previous = (before, p.last_feed, p.daily_count);
                p.recent_commands.insert(0, id.clone());
                p.recent_commands.truncate(128);
                p.last_attempt = Some(now);
                p.last_feed = Some(now);
                p.daily_count = before + 1;
                Ok(previous)
            })
            .await?;
        self.ws_hub.broadcast(WsEvent::FeedingStatus {
            run_state: FeedingRunState::Feeding,
            is_simulated: false,
            message: "Mengirim perintah ke ThingSpeak.".into(),
            today_count: before,
            last_feeding: None,
        });
        let result = self
            .thingspeak
            .execute_feeding(&id, req.portion_grams)
            .await;
        let limited = result.as_ref().is_err_and(|e| e.is::<RateLimit>());
        let accepted = result.is_ok();
        let message = match &result {
            Ok(ack) => ack.message.clone(),
            Err(e) => e.to_string(),
        };
        let finished = Utc::now();
        // Only a definite rejection releases the reserved portion. A timeout may have moved the servo.
        if let Err(e) = self
            .prefs
            .update(|p| {
                p.last_attempt = Some(finished);
                if limited {
                    p.last_feed = old_time;
                    p.daily_count = old_count;
                } else {
                    p.last_feed = Some(finished);
                }
                Ok(())
            })
            .await
        {
            tracing::error!(%e,"Gagal memperbarui pengaman pakan");
        }
        let log = FeedingLog {
            id: Uuid::new_v4().to_string(),
            command_id: id.clone(),
            device_id: DEFAULT_DEVICE_ID.into(),
            portion_size: req.portion_size,
            portion_grams: req.portion_grams,
            status: if accepted { "success" } else { "failed" }.into(),
            source: if schedule.is_some() {
                "Automatic"
            } else {
                "Manual"
            }
            .into(),
            is_simulated: false,
            error_message: (!accepted).then(|| message.clone()),
            executed_at: finished,
        };
        {
            let mut rt = self.runtime.write().await;
            rt.feeding_logs.insert(0, log.clone());
            rt.feeding_logs.truncate(20);
        }
        self.ws_hub.broadcast(WsEvent::FeedingStatus {
            run_state: if accepted {
                FeedingRunState::Completed
            } else {
                FeedingRunState::Failed
            },
            is_simulated: false,
            message: message.clone(),
            today_count: if limited { before } else { before + 1 },
            last_feeding: Some(log),
        });
        self.notify(
            "feeding",
            if accepted { "info" } else { "critical" },
            if accepted {
                "Perintah diterima ThingSpeak"
            } else {
                "Perintah pakan gagal"
            },
            &message,
        )
        .await;
        if limited {
            return Err(AppError::RateLimited(message));
        }
        if !accepted {
            return Err(AppError::Upstream(message));
        }
        Ok(CommandResponse {
            ok: true,
            command_id: id,
            message,
            is_simulated: false,
        })
    }
}
