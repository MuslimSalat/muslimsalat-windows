//! Everything the screens show, worked out here so that the pages only draw it.

use crate::cache::Cache;
use crate::config;
use crate::geo;
use crate::model::{Prayer, instant};
use crate::schedule::{separate_imsak, time_text};
use crate::settings::{Mode, Settings};
use crate::updates::{Memory, Offer};
use chrono::{DateTime, Datelike, Duration, NaiveDateTime, Utc, Weekday};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    NoPlace,
    Loading,
    /// A place is chosen but there are no times for today.
    NoData,
    Ready,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum RowState {
    Past,
    Now,
    Next,
    Upcoming,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    /// A prayer's key, "suhoor" or "imsak".
    pub key: &'static str,
    pub name: String,
    pub time: String,
    pub state: RowState,
    /// `None`: this row has no alert of its own to set.
    pub mode: Option<Mode>,
    pub sub: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Next {
    pub key: &'static str,
    pub name: String,
    pub time: String,
    pub at_ms: i64,
    /// The time before it, for the progress bar.
    pub from_ms: i64,
    pub tomorrow: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Ramadan {
    pub day: u32,
    pub iftar: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Banner {
    /// "required", "offline", "error", "notice", "update" or "installing".
    pub kind: &'static str,
    pub title: String,
    pub body: String,
    pub url: String,
    /// The version or notice id to remember when it is closed.
    pub dismiss: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Playing {
    pub name: String,
    pub time: String,
    pub place: String,
    pub started_ms: i64,
    pub seconds: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    Offline,
    Server,
}

/// What is going on right now, apart from the settings and the cache.
#[derive(Debug, Clone, Default)]
pub struct Live {
    pub fetching: bool,
    pub trouble: Option<Trouble>,
    pub playing: Option<Playing>,
    pub paused: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct View {
    pub status: Status,
    pub place: String,
    /// "Times: <mosque or method>" (SPEC §2).
    pub times_by: String,
    pub date: String,
    pub hijri: String,
    pub ramadan: Option<Ramadan>,
    pub next: Option<Next>,
    pub rows: Vec<Row>,
    pub banner: Option<Banner>,
    pub playing: Option<Playing>,
    pub paused: bool,
    pub qibla: Option<f64>,
    pub qibla_words: &'static str,
    pub makkah_km: Option<u32>,
}

struct Event {
    prayer: Prayer,
    local: NaiveDateTime,
    at: DateTime<Utc>,
    friday: bool,
    ramadan: bool,
}

fn events(cache: &Cache, s: &Settings, now: DateTime<Utc>) -> Vec<Event> {
    let Some(tz) = cache.place.tz() else { return Vec::new() };
    let today = cache.today(now);
    let mut out = Vec::new();
    for offset in -2..=2 {
        let Some(day) = cache.day(today + Duration::days(offset)) else { continue };
        let ramadan = cache.hijri(day.date, s.hijri_adjust).is_some_and(|h| h.is_ramadan());
        for p in Prayer::ALL {
            let local = day.time(p);
            out.push(Event { prayer: p, local, at: instant(tz, local), friday: day.date.weekday() == Weekday::Fri, ramadan });
        }
    }
    // Where Isha meets the next Fajr, Fajr is the one that counts.
    out.sort_by(|a, b| a.at.cmp(&b.at).then((a.prayer != Prayer::Fajr).cmp(&(b.prayer != Prayer::Fajr))));
    out.dedup_by(|later, kept| later.at == kept.at);
    out
}

fn banner(s: &Settings, cache: Option<&Cache>, memory: &Memory, live: &Live, status: Status, now: DateTime<Utc>) -> Option<Banner> {
    if live.playing.is_some() {
        return None;
    }
    let of = |kind, title: String, body: String, url: String, dismiss| Some(Banner { kind, title, body, url, dismiss });
    if let Some(Offer::Required { message, url, .. }) = memory.required(config::VERSION) {
        let body = if message.is_empty() { "A newer version fixes something important.".to_string() } else { message };
        return of("required", "Please update".into(), format!("{body} Your times and alerts keep working."), url, None);
    }
    if status == Status::NoData && !live.fetching {
        return of("error", "No times saved for today".into(), "Connect to the internet once. Alerts are paused until then.".into(), String::new(), None);
    }
    if let (Some(trouble), Some(c)) = (live.trouble, cache) {
        // The newly chosen place has not arrived yet: say whose times these still are.
        if s.query().is_some_and(|q| q.place != c.query.place) {
            let body = format!("The new place could not be fetched. These times and alerts are still for {}.", c.place.short_label());
            return of(if trouble == Trouble::Offline { "offline" } else { "error" }, "Still the old place".into(), body, String::new(), None);
        }
        let saved = c.fetched_at.format("%-d %B").to_string();
        let until = c.last_day().filter(|d| *d >= c.today(now)).map(|d| format!(" Alerts still work until {}.", d.format("%-d %B"))).unwrap_or_default();
        return match trouble {
            Trouble::Offline => of("offline", "Offline".into(), format!("Using times saved on {saved}.{until}"), String::new(), None),
            Trouble::Server => of("error", "Could not update".into(), format!("The server did not answer. Times saved on {saved} are in use; the app will try again."), String::new(), None),
        };
    }
    match memory.quiet_offer(config::VERSION)? {
        Offer::Notice { id, text, url } => of("notice", "Notice".into(), text, url, Some(id)),
        Offer::Available { version, message, url } => of("update", format!("Update available \u{b7} {version}"), message, url, Some(version)),
        Offer::Required { .. } => None,
    }
}

pub fn build(s: &Settings, cache: Option<&Cache>, memory: &Memory, live: &Live, h24: bool, now: DateTime<Utc>) -> View {
    let h24 = s.time_24h.unwrap_or(h24);
    let today = cache.map(|c| c.today(now));
    let day = cache.zip(today).and_then(|(c, d)| c.day(d));
    let status = match (&s.place, day) {
        (None, _) => Status::NoPlace,
        (_, Some(_)) => Status::Ready,
        _ if live.fetching => Status::Loading,
        _ => Status::NoData,
    };
    let place = cache.map(|c| c.place.label()).or_else(|| s.place.as_ref().map(|p| p.label.clone())).unwrap_or_default();
    let times_by = cache.map(|c| c.place.method_name.clone()).filter(|m| !m.is_empty()).map(|m| format!("Times: {m}")).unwrap_or_default();
    let mut view = View {
        status,
        place,
        times_by,
        date: today.map(|d| d.format("%A %-d %B").to_string()).unwrap_or_default(),
        hijri: String::new(),
        ramadan: None,
        next: None,
        rows: Vec::new(),
        banner: banner(s, cache, memory, live, status, now),
        playing: live.playing.clone(),
        paused: live.paused,
        qibla: cache.map(|c| c.place.qibla),
        qibla_words: cache.map_or("", |c| geo::compass_words(c.place.qibla)),
        makkah_km: cache.map(|c| geo::distance_km((c.place.latitude, c.place.longitude), geo::KAABA).round() as u32),
    };
    let (Some(cache), Some(day), Some(tz)) = (cache, day, cache.and_then(|c| c.place.tz())) else { return view };
    let hijri = cache.hijri(day.date, s.hijri_adjust).unwrap_or(day.hijri);
    view.hijri = hijri.long();
    let ramadan = hijri.is_ramadan();
    view.ramadan = ramadan.then(|| Ramadan { day: hijri.day, iftar: time_text(day.maghrib, h24) });

    let all = events(cache, s, now);
    let next = all.iter().find(|e| e.at > now && e.prayer.is_prayer());
    let current = all.iter().rev().find(|e| e.at <= now).filter(|e| e.prayer.is_prayer());
    view.next = next.map(|n| Next {
        key: n.prayer.key(),
        name: n.prayer.label(n.friday, n.ramadan).to_string(),
        time: time_text(n.local, h24),
        at_ms: n.at.timestamp_millis(),
        from_ms: all.iter().rev().find(|e| e.at <= now).map_or(now.timestamp_millis(), |e| e.at.timestamp_millis()),
        tomorrow: n.local.date() > day.date && n.prayer == Prayer::Fajr,
    });

    let state_of = |at: DateTime<Utc>| {
        if next.is_some_and(|n| n.at == at) {
            RowState::Next
        } else if current.is_some_and(|c| c.at == at) {
            RowState::Now
        } else if at <= now {
            RowState::Past
        } else {
            RowState::Upcoming
        }
    };
    let imsak = separate_imsak(day);
    let extra = |key, name: &str, local: NaiveDateTime, mode, sub| {
        let at = instant(tz, local);
        Row { key, name: name.to_string(), time: time_text(local, h24), state: if at <= now { RowState::Past } else { RowState::Upcoming }, mode, sub }
    };
    if ramadan {
        if s.suhoor_minutes > 0 {
            let at = imsak.unwrap_or(day.fajr) - Duration::minutes(s.suhoor_minutes.into());
            view.rows.push(extra("suhoor", "Suhoor reminder", at, Some(Mode::Chime), None));
        }
        if let Some(i) = imsak {
            view.rows.push(extra("imsak", "Imsak", i, Some(if s.imsak_alert { Mode::Chime } else { Mode::Off }), Some("Stop eating soon")));
        }
    }
    for p in Prayer::ALL {
        let local = day.time(p);
        let mut name = p.label(day.date.weekday() == Weekday::Fri, ramadan).to_string();
        let mut sub = None;
        if ramadan && p == Prayer::Fajr {
            if imsak.is_none() {
                name = "Fajr \u{b7} Imsak".into();
            }
            sub = Some("Fajr ends suhoor");
        }
        view.rows.push(Row { key: p.key(), name, time: time_text(local, h24), state: state_of(instant(tz, local)), mode: Some(s.alerts.get(p)), sub });
    }
    view
}

/// The tray tooltip: two lines, within the 127 characters Windows allows.
pub fn tooltip(view: &View, now: DateTime<Utc>) -> String {
    let text = match (&view.next, &view.playing) {
        (_, Some(p)) => format!("{} adhan \u{b7} {}\nClick to open; Stop is in the menu", p.name, p.time),
        (Some(n), _) => {
            let minutes = ((n.at_ms - now.timestamp_millis()).max(0) + 59_999) / 60_000;
            let left = if minutes >= 60 { format!("{} h {} min", minutes / 60, minutes % 60) } else { format!("{minutes} min") };
            let hijri = view.hijri.rsplit_once(' ').map_or(view.hijri.as_str(), |(a, _)| a);
            let city = view.place.split(',').next().unwrap_or_default();
            format!("{} in {left} \u{b7} {}\n{city} \u{b7} {hijri}", n.name, n.time)
        }
        _ if view.status == Status::NoPlace => "MuslimSalat\nChoose your place".into(),
        _ => "MuslimSalat\nNo prayer times yet".into(),
    };
    let units: Vec<u16> = text.encode_utf16().take(127).collect();
    String::from_utf16_lossy(&units)
}
