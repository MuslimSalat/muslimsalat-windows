//! What the app does by itself: watch the clock, call the prayers, fetch times, follow the
//! location and look for updates.

use crate::app::{Inner, Shared, Sounding, device_tz};
use crate::audio::Clip;
use crate::net::Failure;
use crate::{tray, windows};
use chrono::{DateTime, Duration, NaiveTime, Utc};
use ms_core::cache;
use ms_core::engine::{self, Action, Sound};
use ms_core::geo;
use ms_core::model::instant;
use ms_core::schedule::{self, Alert, Kind};
use ms_core::settings::{Mode, Place, Settings};
use ms_core::view::{Playing, Trouble};
use ms_platform::{Backup, Toast};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

pub type State = Arc<Shared>;

pub fn shared(app: &AppHandle) -> State {
    app.state::<State>().inner().clone()
}

pub fn start(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            step(&app);
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    });
}

fn alerts(inner: &Inner, now: DateTime<Utc>) -> Vec<Alert> {
    match (&inner.cache, &inner.settings.place) {
        (Some(c), Some(_)) => schedule::between(c, &inner.settings, inner.engine.horizon(now), now),
        _ => Vec::new(),
    }
}

fn step(app: &AppHandle) {
    let s = shared(app);
    let now = s.now();
    let actions = {
        let mut inner = s.lock();
        if engine::jumped(inner.last_tick, now) {
            s.log(&format!("the clock moved {} s: woke up or was changed", (now - inner.last_tick).num_seconds()));
            // Sound left over from before the sleep would be a late adhan.
            if inner.adhan.take().is_some() {
                s.player.stop();
            }
            inner.retry_at = None;
            inner.next_check = now;
            inner.next_locate = now;
            s.h24.store(ms_platform::uses_24h(), Ordering::Relaxed);
        }
        inner.last_tick = now;
        if inner.session.paused_until.is_some_and(|t| t <= now) {
            inner.session.paused_until = None;
            s.save("session.json", &inner.session);
        }
        let due = alerts(&inner, now);
        let before = inner.engine.clone();
        let actions = inner.engine.tick(&due, now);
        if inner.engine != before {
            s.save("state.json", &inner.engine);
        }
        actions
    };
    for action in actions {
        perform(&s, action, now);
    }
    fetch(app, &s);
    check_updates(app, &s);
    follow_location(app, &s);
    publish(app);
}

fn perform(s: &State, action: Action, now: DateTime<Utc>) {
    let mut inner = s.lock();
    let place = inner.cache.as_ref().map(|c| c.place.short_label().to_string()).unwrap_or_default();
    let h24 = s.h24(&inner.settings);
    let toast = match action {
        Action::Due(alert) => {
            let paused = inner.session.paused_until.is_some_and(|t| t > now);
            let how = engine::delivery(&alert, &inner.settings, ms_platform::quiet(), paused);
            let playing = how.sound == Some(Sound::Adhan);
            let (title, body) = alert.message(&place, h24, playing);
            s.log(&format!("{} due, {} s after its time, sound {:?}", alert.id, (now - alert.at).num_seconds(), how.sound));
            match how.sound {
                Some(Sound::Adhan) => {
                    let clip = match alert.kind {
                        Kind::Prayer(p) => Clip::for_prayer(p),
                        _ => Clip::Adhan,
                    };
                    let id = s.player.play(clip, inner.settings.volume);
                    inner.preview = None;
                    inner.adhan = Some(Sounding {
                        id,
                        tag: alert.id.clone(),
                        what: Playing {
                            name: alert.name().to_string(),
                            time: schedule::time_text(alert.local, h24),
                            place: place.clone(),
                            started_ms: now.timestamp_millis(),
                            seconds: clip.seconds(),
                        },
                    });
                }
                // A chime never cuts an adhan off.
                Some(Sound::Chime) if inner.adhan.is_none() => {
                    inner.preview = None;
                    s.player.play(Clip::Chime, inner.settings.volume);
                }
                _ => {}
            }
            Toast { tag: alert.id.clone(), title, body, urgent: how.urgent, sound: how.toast_sound, stop: playing }
        }
        Action::Missed { latest, count } => {
            let slept = latest.at >= inner.started_at;
            let (title, body) = engine::missed_message(&latest, count, slept, now, h24);
            s.log(&format!("{} missed by {} s ({count} in all), not sounded", latest.id, (now - latest.at).num_seconds()));
            Toast { tag: "missed".into(), title, body, ..Toast::default() }
        }
    };
    drop(inner);
    if let Err(e) = ms_platform::notify(&toast) {
        s.log(&format!("notification failed: {e}"));
    }
}

/// Stops the adhan or a preview.
pub fn stop_sound(app: &AppHandle) {
    let s = shared(app);
    let tag = {
        let mut inner = s.lock();
        inner.preview = None;
        s.player.stop();
        inner.adhan.take().map(|a| a.tag)
    };
    if let Some(tag) = tag {
        s.log(&format!("{tag} stopped by the user"));
        ms_platform::remove(&tag);
    }
    publish(app);
}

/// A clip ended by itself, or could not be played.
pub fn sound_ended(app: &AppHandle, id: u64, result: Result<(), String>) {
    let s = shared(app);
    {
        let mut inner = s.lock();
        if inner.adhan.as_ref().is_some_and(|a| a.id == id) {
            inner.adhan = None;
        }
        if inner.preview.is_some_and(|p| p.0 == id) {
            inner.preview = None;
        }
    }
    if let Err(e) = result {
        s.log(&format!("sound could not be played: {e}"));
    }
    publish(app);
}

pub fn preview(app: &AppHandle, clip: Clip) {
    let s = shared(app);
    {
        let mut inner = s.lock();
        // A real adhan is not interrupted by a try-out.
        if inner.adhan.is_some() {
            return;
        }
        let id = s.player.play(clip, inner.settings.volume);
        inner.preview = Some((id, if clip == Clip::Adhan { "adhan" } else { "chime" }));
    }
    publish(app);
}

pub enum Pause {
    Hour,
    Tomorrow,
    Resume,
}

pub fn pause(app: &AppHandle, how: Pause) {
    let s = shared(app);
    let now = s.now();
    {
        let mut inner = s.lock();
        inner.session.paused_until = match how {
            Pause::Hour => Some(now + Duration::hours(1)),
            Pause::Tomorrow => Some(match inner.cache.as_ref().and_then(|c| c.place.tz().map(|tz| (c.today(now), tz))) {
                Some((today, tz)) => instant(tz, (today + Duration::days(1)).and_time(NaiveTime::MIN)),
                None => now + Duration::hours(12),
            }),
            Pause::Resume => None,
        };
        if inner.session.paused_until.is_some() && inner.adhan.take().is_some() {
            s.player.stop();
        }
        s.save("session.json", &inner.session);
    }
    publish(app);
}

/// Takes new settings into use.
pub fn apply(app: &AppHandle, mut new: Settings) {
    let s = shared(app);
    let now = s.now();
    new.normalise();
    let (login, pill) = {
        let mut inner = s.lock();
        let old = std::mem::replace(&mut inner.settings, new);
        if old.rearms(&inner.settings) {
            inner.engine.arm(now);
            s.save("state.json", &inner.engine);
        }
        if old.query() != inner.settings.query() {
            inner.retry_at = None;
            inner.failures = 0;
            inner.trouble = None;
            inner.place_problem = None;
        }
        if old.volume != inner.settings.volume {
            s.player.volume(inner.settings.volume);
        }
        if inner.settings.auto_location && !old.auto_location {
            inner.next_locate = now;
        }
        if !inner.settings.auto_location {
            inner.location_problem = None;
        }
        s.save("settings.json", &inner.settings);
        let login = (old.launch_at_login != inner.settings.launch_at_login).then_some(inner.settings.launch_at_login);
        (login, inner.settings.pill || inner.settings.tray_shows == ms_core::settings::TrayShows::NameTime)
    };
    if let Some(on) = login {
        set_startup(&s, on);
    }
    windows::sync_theme(app);
    windows::sync_pill(app, pill);
    publish(app);
}

pub fn set_startup(s: &State, on: bool) {
    match ms_platform::set_launch_at_login(on) {
        Ok(state) => s.lock().startup = state,
        Err(e) => s.log(&format!("start with Windows: {e}")),
    }
}

fn backoff(failures: u32) -> Duration {
    Duration::seconds(match failures {
        0 | 1 => 30,
        2 => 120,
        3 => 600,
        _ => 1800,
    })
}

fn fetch(app: &AppHandle, s: &State) {
    let now = s.now();
    let tz = device_tz();
    let job = {
        let mut inner = s.lock();
        let Some(query) = inner.settings.query() else { return };
        if inner.fetching || inner.retry_at.is_some_and(|t| t > now) {
            return;
        }
        let today = inner.cache.as_ref().filter(|c| c.query == query).map_or(now.date_naive(), |c| c.today(now));
        let Some(plan) = cache::plan(inner.cache.as_ref(), &query, today, &tz, inner.memory.data_version()) else {
            inner.trouble = None;
            return;
        };
        inner.fetching = true;
        (query, plan, inner.memory.data_version().map(str::to_string))
    };
    let (app, s) = (app.clone(), s.clone());
    std::thread::spawn(move || {
        let (query, plan, version) = job;
        let answers: Result<Vec<_>, Failure> = plan.months.iter().map(|m| s.client.month(&query, *m).map(|a| (*m, a))).collect();
        let now = s.now();
        {
            let mut inner = s.lock();
            inner.fetching = false;
            // The place or method changed while this was on its way.
            if inner.settings.query().as_ref() != Some(&query) {
                return;
            }
            match answers {
                Ok(answers) => {
                    let old = inner.cache.clone();
                    match cache::apply(old, &plan, &query, answers, &tz, version, now) {
                        Some(fresh) => {
                            s.log(&format!("times fetched for {} ({} month(s))", fresh.place.label(), plan.months.len()));
                            if let Some(p) = inner.settings.place.as_mut() {
                                p.label = fresh.place.label();
                            }
                            s.save("settings.json", &inner.settings);
                            s.save("cache.json", &fresh);
                            inner.cache = Some(fresh);
                            if plan.replace {
                                let past = alerts(&inner, now);
                                inner.engine.settle(&past, now);
                                s.save("state.json", &inner.engine);
                            }
                            inner.trouble = None;
                            inner.place_problem = None;
                            inner.failures = 0;
                            inner.retry_at = None;
                        }
                        None => failed(&s, &mut inner, Failure::Server("an incomplete answer".into()), now),
                    }
                }
                Err(f) => failed(&s, &mut inner, f, now),
            }
        }
        publish(&app);
    });
}

fn failed(s: &Shared, inner: &mut Inner, f: Failure, now: DateTime<Utc>) {
    s.log(&format!("times not fetched: {f}"));
    inner.failures += 1;
    inner.retry_at = Some(now + backoff(inner.failures));
    inner.trouble = Some(match f {
        Failure::Offline(_) => Trouble::Offline,
        Failure::Server(_) => Trouble::Server,
        Failure::NotFound(m) => {
            inner.place_problem = Some(m);
            Trouble::Server
        }
    });
}

fn check_updates(app: &AppHandle, s: &State) {
    let now = s.now();
    let etag = {
        let mut inner = s.lock();
        if inner.checking || inner.next_check > now {
            return;
        }
        // The answer may be reused for an hour (SPEC §7).
        if inner.memory.checked_at.is_some_and(|t| now >= t && now - t < Duration::hours(1)) {
            inner.next_check = now + Duration::hours(1);
            return;
        }
        inner.checking = true;
        inner.next_check = now + Duration::hours(24);
        inner.memory.feed.as_ref().and(inner.memory.etag.clone())
    };
    let (app, s) = (app.clone(), s.clone());
    std::thread::spawn(move || {
        let answer = s.client.apps(etag.as_deref());
        let store = if ms_platform::is_packaged() { ms_platform::store_update_ready().ok() } else { None };
        let now = s.now();
        {
            let mut inner = s.lock();
            inner.checking = false;
            if let Some(ready) = store {
                inner.store_update = ready;
            }
            match answer {
                Ok(new) => {
                    if let Some((feed, etag)) = new {
                        if inner.memory.data_version() != Some(feed.data_version.as_str()) {
                            // New data on the server: the saved list of methods is old too.
                            inner.methods.clear();
                            s.save("methods.json", &inner.methods);
                            inner.retry_at = None;
                        }
                        inner.memory.feed = Some(feed);
                        inner.memory.etag = etag;
                    }
                    inner.memory.checked_at = Some(now);
                    s.save("updates.json", &inner.memory);
                }
                // Offline or not there: say nothing, look again later.
                Err(e) => {
                    s.log(&format!("update check: {e}"));
                    inner.next_check = now + Duration::hours(1);
                }
            }
        }
        publish(&app);
    });
}

fn follow_location(app: &AppHandle, s: &State) {
    let now = s.now();
    {
        let mut inner = s.lock();
        if !inner.settings.auto_location || inner.locating || inner.next_locate > now {
            return;
        }
        inner.locating = true;
        inner.next_locate = now + Duration::minutes(30);
    }
    let (app, s) = (app.clone(), s.clone());
    std::thread::spawn(move || {
        let found = ms_platform::locate();
        let change = {
            let mut inner = s.lock();
            inner.locating = false;
            match found {
                Ok((lat, lng)) => {
                    inner.location_problem = None;
                    let current = inner.settings.place.as_ref().map(|p| p.query.clone());
                    geo::moved(current.as_deref(), lat, lng).filter(|_| inner.settings.auto_location).map(|query| {
                        let mut new = inner.settings.clone();
                        new.place = Some(Place { label: "Current location".into(), query });
                        new
                    })
                }
                Err(e) => {
                    s.log(&format!("location: {e:?}"));
                    inner.location_problem = Some(match e {
                        ms_platform::LocateError::Denied => "denied",
                        ms_platform::LocateError::Unavailable(_) => "unavailable",
                    });
                    None
                }
            }
        };
        match change {
            Some(new) => apply(&app, new),
            None => publish(&app),
        }
    });
}

/// Hands the coming week's notifications to Windows, so that something still arrives while the
/// app is quit.
pub fn hand_over(app: &AppHandle) {
    let s = shared(app);
    let now = s.now();
    let items: Vec<Backup> = {
        let inner = s.lock();
        let Some(c) = inner.cache.as_ref().filter(|_| inner.settings.keep_notifications_on_quit && inner.settings.place.is_some()) else {
            return;
        };
        let h24 = s.h24(&inner.settings);
        schedule::between(c, &inner.settings, now + Duration::seconds(30), now + Duration::days(7))
            .into_iter()
            .map(|a| {
                let (title, body) = a.message(c.place.short_label(), h24, false);
                let takbir = a.mode == Mode::Adhan && matches!(a.kind, Kind::Prayer(_));
                Backup { tag: a.id, title, body, at_unix_ms: a.at.timestamp_millis(), takbir }
            })
            .collect()
    };
    if let Err(e) = ms_platform::schedule_backup(&items) {
        s.log(&format!("notifications could not be handed over: {e}"));
    }
}

/// Redraws the tray and tells the open pages, when anything they show has changed.
pub fn publish(app: &AppHandle) {
    let s = shared(app);
    let payload = s.payload();
    tray::update(app, &s, &payload);
    let Ok(mut value) = serde_json::to_value(&payload) else { return };
    let now_ms = value.as_object_mut().and_then(|o| o.remove("now_ms"));
    let text = value.to_string();
    {
        let mut last = s.published.lock().unwrap_or_else(|p| p.into_inner());
        if *last == text {
            return;
        }
        *last = text;
    }
    if let (Some(o), Some(n)) = (value.as_object_mut(), now_ms) {
        o.insert("now_ms".into(), n);
    }
    let _ = app.emit("state", value);
}
