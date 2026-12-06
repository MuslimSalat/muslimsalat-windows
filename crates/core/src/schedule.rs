//! Which alerts are due, by the rules of SPEC §3.

use crate::cache::Cache;
use crate::model::{Day, Prayer, instant};
use crate::settings::{Mode, Settings};
use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, Utc, Weekday};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// The time itself. In Ramadan the Maghrib one is also Iftar: there is no second alert.
    Prayer(Prayer),
    /// "Asr in 10 minutes".
    Reminder(Prayer, u32),
    /// Wake-up call before Imsak. Never an adhan.
    Suhoor(u32),
    /// Only where Imsak is earlier than Fajr. Never an adhan.
    Imsak,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Alert {
    /// "2026-12-06.asr": the day at the place and what it is.
    pub id: String,
    pub kind: Kind,
    pub at: DateTime<Utc>,
    pub local: NaiveDateTime,
    pub mode: Mode,
    pub friday: bool,
    /// The day of Ramadan, in Ramadan.
    pub ramadan: Option<u32>,
    pub fajr: NaiveDateTime,
    pub imsak: Option<NaiveDateTime>,
}

pub fn time_text(t: NaiveDateTime, h24: bool) -> String {
    if h24 { t.format("%H:%M").to_string() } else { t.format("%-I:%M %p").to_string() }
}

/// Imsak when it is a time of its own. Where the country's practice has none, the API gives
/// Fajr's time: then there is one row and one alert, Fajr's.
pub fn separate_imsak(day: &Day) -> Option<NaiveDateTime> {
    day.imsak.filter(|i| *i < day.fajr)
}

fn rank(k: Kind) -> u8 {
    match k {
        Kind::Prayer(Prayer::Fajr) => 0,
        Kind::Prayer(Prayer::Sunrise) => 2,
        Kind::Prayer(_) => 1,
        Kind::Imsak => 3,
        Kind::Suhoor(_) => 4,
        Kind::Reminder(..) => 5,
    }
}

fn day_alerts(cache: &Cache, s: &Settings, day: &Day, out: &mut Vec<Alert>) {
    let Some(tz) = cache.place.tz() else { return };
    let hijri = cache.hijri(day.date, s.hijri_adjust).unwrap_or(day.hijri);
    let ramadan = hijri.is_ramadan().then_some(hijri.day);
    let friday = day.date.weekday() == Weekday::Fri;
    let imsak = separate_imsak(day);
    let mut push = |name: String, kind: Kind, local: NaiveDateTime, mode: Mode| {
        out.push(Alert {
            id: format!("{}.{name}", day.date.format("%Y-%m-%d")),
            kind,
            at: instant(tz, local),
            local,
            mode,
            friday,
            ramadan,
            fajr: day.fajr,
            imsak,
        });
    };
    for p in Prayer::ALL {
        let mode = s.alerts.get(p);
        if mode == Mode::Off {
            continue;
        }
        push(p.key().into(), Kind::Prayer(p), day.time(p), mode);
        if p.is_prayer() && s.reminder_minutes > 0 {
            let at = day.time(p) - Duration::minutes(s.reminder_minutes.into());
            push(format!("{}.pre", p.key()), Kind::Reminder(p, s.reminder_minutes), at, Mode::Silent);
        }
    }
    if ramadan.is_some() {
        if s.suhoor_minutes > 0 {
            let at = imsak.unwrap_or(day.fajr) - Duration::minutes(s.suhoor_minutes.into());
            push("suhoor".into(), Kind::Suhoor(s.suhoor_minutes), at, Mode::Chime);
        }
        if let (Some(i), true) = (imsak, s.imsak_alert) {
            push("imsak".into(), Kind::Imsak, i, Mode::Chime);
        }
    }
}

/// Every alert after `from` and up to `to`, in order, never two at the same minute.
pub fn between(cache: &Cache, s: &Settings, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<Alert> {
    // A day's alerts can fall on the evening before it or after midnight following it.
    let first: NaiveDate = from.date_naive() - Duration::days(3);
    let last: NaiveDate = to.date_naive() + Duration::days(3);
    let mut out = Vec::new();
    for day in cache.days().filter(|d| d.date >= first && d.date <= last) {
        day_alerts(cache, s, day, &mut out);
    }
    out.sort_by(|a, b| a.at.cmp(&b.at).then(rank(a.kind).cmp(&rank(b.kind))).then(a.id.cmp(&b.id)));
    out.dedup_by(|later, kept| later.at == kept.at);
    out.retain(|a| a.at > from && a.at <= to);
    out
}

impl Alert {
    pub fn name(&self) -> &'static str {
        match self.kind {
            Kind::Prayer(p) | Kind::Reminder(p, _) => p.label(self.friday, self.ramadan.is_some()),
            Kind::Suhoor(_) => "Suhoor",
            Kind::Imsak => "Imsak",
        }
    }

    /// Title and body of the notification.
    pub fn message(&self, place: &str, h24: bool, playing: bool) -> (String, String) {
        let t = |x| time_text(x, h24);
        match self.kind {
            Kind::Prayer(p) => {
                let title = format!("{} \u{b7} {}", self.name(), t(self.local));
                let body = match (p, self.ramadan) {
                    (Prayer::Maghrib, Some(d)) => format!("Time to break your fast \u{b7} Ramadan {d}"),
                    (Prayer::Fajr, Some(_)) => "Fajr ends suhoor".to_string(),
                    (Prayer::Fajr, None) if playing => "Prayer is better than sleep".to_string(),
                    (Prayer::Sunrise, _) => format!("The time for Fajr has ended \u{b7} {place}"),
                    _ if playing => format!("{place} \u{b7} adhan playing"),
                    _ => place.to_string(),
                };
                (title, body)
            }
            Kind::Reminder(_, m) => (format!("{} in {m} minutes", self.name()), format!("{} \u{b7} {place}", t(self.local + Duration::minutes(m.into())))),
            Kind::Suhoor(m) => match self.imsak {
                Some(i) => (format!("Suhoor ends in {m} minutes"), format!("Imsak {} \u{b7} Fajr {}", t(i), t(self.fajr))),
                None => (format!("Suhoor ends in {m} minutes"), format!("Fajr {}", t(self.fajr))),
            },
            Kind::Imsak => ("Imsak \u{2014} stop eating soon".to_string(), format!("Fajr ends suhoor at {}", t(self.fajr))),
        }
    }
}
