//! The offline rule (SPEC §2): times are kept a month at a time and every alert is made from
//! them. New data replaces old only once it has arrived whole, so a failed fetch never leaves the
//! app without alerts.

use crate::api::{Answer, Query};
use crate::config::NEXT_MONTH_DAYS;
use crate::hijri::Hijri;
use crate::model::{Day, PlaceInfo};
use chrono::{DateTime, Datelike, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type Month = (i32, u32);

fn key((y, m): Month) -> String {
    format!("{y:04}-{m:02}")
}

pub fn month_of(d: NaiveDate) -> Month {
    (d.year(), d.month())
}

pub fn next_month((y, m): Month) -> Month {
    if m == 12 { (y + 1, 1) } else { (y, m + 1) }
}

/// The current month, and the next one near its end.
pub fn wanted(today: NaiveDate) -> Vec<Month> {
    let this = month_of(today);
    let next = next_month(this);
    let first_of_next = NaiveDate::from_ymd_opt(next.0, next.1, 1).unwrap_or(today);
    if (first_of_next - today).num_days() <= i64::from(NEXT_MONTH_DAYS) { vec![this, next] } else { vec![this] }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cache {
    pub query: Query,
    /// The PC's time zone when this was fetched; a change refetches.
    pub device_tz: String,
    /// `data_version` of `/api/apps.json` when this was fetched, if it was known.
    pub data_version: Option<String>,
    pub fetched_at: DateTime<Utc>,
    pub place: PlaceInfo,
    months: BTreeMap<String, Vec<Day>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub months: Vec<Month>,
    /// The fetched months replace the cache; otherwise they join it.
    pub replace: bool,
}

/// What has to be fetched now; `None` when the cache is enough.
pub fn plan(cache: Option<&Cache>, query: &Query, today: NaiveDate, device_tz: &str, data_version: Option<&str>) -> Option<Plan> {
    let Some(c) = cache.filter(|c| &c.query == query) else {
        return Some(Plan { months: wanted(today), replace: true });
    };
    let changed = data_version.is_some_and(|v| c.data_version.as_deref() != Some(v));
    if changed || c.device_tz != device_tz {
        return Some(Plan { months: wanted(today), replace: true });
    }
    let missing: Vec<Month> = wanted(today).into_iter().filter(|m| !c.months.contains_key(&key(*m))).collect();
    (!missing.is_empty()).then_some(Plan { months: missing, replace: false })
}

/// Puts a complete fetch into the cache. `answers` must hold every month of the plan.
pub fn apply(
    old: Option<Cache>,
    plan: &Plan,
    query: &Query,
    answers: Vec<(Month, Answer)>,
    device_tz: &str,
    data_version: Option<String>,
    now: DateTime<Utc>,
) -> Option<Cache> {
    if answers.len() != plan.months.len() {
        return None;
    }
    let place = answers.first()?.1.place.clone();
    let mut months = match old {
        Some(c) if !plan.replace => c.months,
        _ => BTreeMap::new(),
    };
    for (m, a) in answers {
        months.insert(key(m), a.days);
    }
    // The month before last is no use any more.
    let keep_from = {
        let (y, m) = month_of((now - Duration::days(32)).date_naive());
        key((y, m))
    };
    months.retain(|k, _| *k >= keep_from);
    Some(Cache { query: query.clone(), device_tz: device_tz.to_string(), data_version, fetched_at: now, place, months })
}

impl Cache {
    pub fn day(&self, date: NaiveDate) -> Option<&Day> {
        self.months.get(&key(month_of(date)))?.iter().find(|d| d.date == date)
    }

    pub fn days(&self) -> impl Iterator<Item = &Day> {
        self.months.values().flatten()
    }

    /// The last day alerts can still be made for.
    pub fn last_day(&self) -> Option<NaiveDate> {
        self.days().map(|d| d.date).max()
    }

    /// The Hijri date of a day with the user's moon-sighting adjustment: the date the calendar
    /// gives that many days away.
    pub fn hijri(&self, date: NaiveDate, adjust: i32) -> Option<Hijri> {
        let base = self.day(date)?.hijri;
        if adjust == 0 {
            return Some(base);
        }
        Some(self.day(date + Duration::days(i64::from(adjust))).map_or_else(|| base.shifted(adjust), |d| d.hijri))
    }

    /// Today at the place.
    pub fn today(&self, now: DateTime<Utc>) -> NaiveDate {
        match self.place.tz() {
            Some(tz) => now.with_timezone(&tz).date_naive(),
            None => now.date_naive(),
        }
    }
}
