//! The MuslimSalat v5 API (SPEC §2): addresses to ask and answers to read.

use crate::hijri::Hijri;
use crate::model::{Day, PlaceInfo};
use crate::settings::AsrChoice;
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What the user chose. `method` and `asr` stay `None` unless picked in Settings, so that the
/// server gives the place its local mosque's timetable.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Query {
    /// A city name or "lat,lng".
    pub place: String,
    pub method: Option<String>,
    pub asr: Option<AsrChoice>,
}

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.trim().bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b',' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    // A place may not climb out of its part of the address.
    if out.chars().all(|c| c == '.') {
        out = out.replace('.', "%2E");
    }
    out
}

fn params(q: &Query, date: Option<NaiveDate>) -> String {
    let mut p = vec!["ramadan=1".to_string()];
    if let Some(d) = date {
        p.push(format!("date={}", d.format("%Y-%m-%d")));
    }
    if let Some(m) = &q.method {
        p.push(format!("method={}", encode(m)));
    }
    if let Some(a) = q.asr {
        p.push(format!("asr={}", a.param()));
    }
    p.join("&")
}

/// A whole month: asking from its first day gives all of it.
pub fn month_url(base: &str, q: &Query, year: i32, month: u32) -> String {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_default();
    format!("{base}/{}/monthly.json?{}", encode(&q.place), params(q, Some(first)))
}

/// One day, to confirm a searched place.
pub fn search_url(base: &str, q: &Query) -> String {
    format!("{base}/{}/daily.json?{}", encode(&q.place), params(q, None))
}

pub fn methods_url(base: &str) -> String {
    format!("{base}/api/methods.json")
}

pub fn apps_url(base: &str) -> String {
    format!("{base}/api/apps.json")
}

#[derive(Debug, PartialEq)]
pub enum Error {
    /// The server does not know the place (`status_valid` 0).
    PlaceNotFound(String),
    Bad(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::PlaceNotFound(m) => write!(f, "{m}"),
            Error::Bad(m) => write!(f, "unexpected answer: {m}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Answer {
    pub place: PlaceInfo,
    pub days: Vec<Day>,
}

fn text(v: &Value, key: &str) -> String {
    match &v[key] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    }
}

fn number(v: &Value, key: &str) -> Option<f64> {
    text(v, key).trim().parse().ok()
}

/// Reads "5:48 am" / "12:05 pm" (and 24-hour "17:03").
pub fn parse_clock(s: &str) -> Option<NaiveTime> {
    let s = s.trim().to_ascii_lowercase();
    let (clock, half) = if let Some(c) = s.strip_suffix("am") {
        (c.trim(), Some(false))
    } else if let Some(c) = s.strip_suffix("pm") {
        (c.trim(), Some(true))
    } else {
        (s.as_str(), None)
    };
    let (h, m) = clock.split_once(':')?;
    let mut h: u32 = h.parse().ok()?;
    let m: u32 = m.parse().ok()?;
    if let Some(pm) = half {
        if !(1..=12).contains(&h) {
            return None;
        }
        h = h % 12 + if pm { 12 } else { 0 };
    }
    NaiveTime::from_hms_opt(h, m, 0)
}

/// Reads "2026-12-6": the API does not pad.
pub fn parse_date(s: &str) -> Option<NaiveDate> {
    let mut it = s.trim().split('-');
    let y = it.next()?.parse().ok()?;
    let m = it.next()?.parse().ok()?;
    let d = it.next()?.parse().ok()?;
    NaiveDate::from_ymd_opt(y, m, d)
}

/// Puts the day's times in order around Dhuhr: what reads earlier than the time before it falls
/// on the next day (summer far north), and a Fajr that reads later than Dhuhr on the day before.
fn day(item: &Value) -> Option<Day> {
    let date = parse_date(&text(item, "date_for"))?;
    let at = |key: &str| parse_clock(&text(item, key)).map(|t| date.and_time(t));
    let dhuhr = at("dhuhr")?;
    let before = |t: NaiveDateTime, limit: NaiveDateTime| if t > limit { t - Duration::days(1) } else { t };
    let after = |t: NaiveDateTime, limit: NaiveDateTime| if t < limit { t + Duration::days(1) } else { t };
    let sunrise = before(at("shurooq")?, dhuhr);
    let fajr = before(at("fajr")?, sunrise);
    let asr = after(at("asr")?, dhuhr);
    let maghrib = after(at("maghrib")?, asr);
    let isha = after(at("isha")?, maghrib);
    let imsak = at("imsak").map(|t| before(t, fajr));
    let hijri = Hijri::parse(&text(item, "hijri_date"))?;
    Some(Day { date, fajr, sunrise, dhuhr, asr, maghrib, isha, imsak, hijri })
}

/// Reads a daily or monthly answer.
pub fn parse(body: &str) -> Result<Answer, Error> {
    let v: Value = serde_json::from_str(body).map_err(|e| Error::Bad(e.to_string()))?;
    if number(&v, "status_valid") != Some(1.0) {
        let why = v["status_error"]["invalid_query"].as_str().map(str::to_string);
        return Err(match why {
            Some(m) => Error::PlaceNotFound(m),
            None => Error::Bad("status_valid is not 1".into()),
        });
    }
    let place = PlaceInfo {
        city: text(&v, "city"),
        state: text(&v, "state"),
        country: text(&v, "country"),
        country_code: text(&v, "country_code"),
        latitude: number(&v, "latitude").ok_or_else(|| Error::Bad("latitude".into()))?,
        longitude: number(&v, "longitude").ok_or_else(|| Error::Bad("longitude".into()))?,
        timezone: text(&v, "timezone_name"),
        qibla: number(&v, "qibla_direction").ok_or_else(|| Error::Bad("qibla_direction".into()))?,
        method_id: text(&v, "prayer_method_id"),
        method_name: text(&v, "prayer_method_name"),
    };
    if place.tz().is_none() {
        return Err(Error::Bad(format!("unknown time zone {:?}", place.timezone)));
    }
    let items = v["items"].as_array().ok_or_else(|| Error::Bad("items".into()))?;
    let days: Vec<Day> = items.iter().filter_map(day).collect();
    if days.is_empty() || days.len() != items.len() {
        return Err(Error::Bad("a day could not be read".into()));
    }
    Ok(Answer { place, days })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub verified: bool,
    #[serde(default)]
    pub settings: Vec<MethodSetting>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MethodSetting {
    pub label: String,
    pub value: String,
}

pub fn parse_methods(body: &str) -> Result<Vec<Method>, Error> {
    let list: Vec<Method> = serde_json::from_str(body).map_err(|e| Error::Bad(e.to_string()))?;
    if list.is_empty() { Err(Error::Bad("no methods".into())) } else { Ok(list) }
}
