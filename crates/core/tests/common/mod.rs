//! Real answers of the API, saved as fixtures, turned into a cache.
#![allow(dead_code)]

use chrono::{DateTime, Datelike, NaiveDate, TimeZone, Utc};
use ms_core::api::{self, Answer, Query};
use ms_core::cache::{self, Cache, Plan};
use ms_core::model::instant;

pub const LONDON_DEC: &str = include_str!("../fixtures/london-2026-12.json");
pub const LONDON_FEB: &str = include_str!("../fixtures/london-2027-02.json");
pub const DUBAI_FEB: &str = include_str!("../fixtures/dubai-2027-02.json");
pub const OSLO_JUN: &str = include_str!("../fixtures/oslo-2027-06.json");
pub const REYKJAVIK_JUN: &str = include_str!("../fixtures/reykjavik-2027-06.json");
pub const METHODS: &str = include_str!("../fixtures/methods.json");
pub const NOT_FOUND: &str = include_str!("../fixtures/not-found.json");
pub const APPS_NOT_DEPLOYED: &str = include_str!("../fixtures/apps-not-deployed.json");

pub fn answer(body: &str) -> Answer {
    api::parse(body).expect("fixture")
}

pub fn query(place: &str) -> Query {
    Query { place: place.into(), ..Query::default() }
}

pub fn cache(body: &str) -> Cache {
    let a = answer(body);
    let month = (a.days[0].date.year(), a.days[0].date.month());
    let plan = Plan { months: vec![month], replace: true };
    let now = utc(month.0, month.1, 6, 0, 0);
    cache::apply(None, &plan, &query("x"), vec![(month, a)], "Europe/London", Some("v1".into()), now).expect("cache")
}

pub fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

pub fn utc(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, min, 0).unwrap()
}

/// A wall-clock time at the cache's place.
pub fn at(c: &Cache, y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Utc> {
    instant(c.place.tz().unwrap(), date(y, m, d).and_hms_opt(h, min, 0).unwrap())
}
