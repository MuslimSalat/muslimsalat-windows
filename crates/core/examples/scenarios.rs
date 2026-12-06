//! Prints what the pages would be told in a set of situations, made from the saved API answers,
//! so that they can be looked at in a browser (tools/preview).

use chrono::{DateTime, Datelike, Duration, TimeZone, Utc};
use ms_core::api::{self, Query};
use ms_core::cache::{self, Cache, Plan};
use ms_core::model::instant;
use ms_core::settings::{Mode, Place, Settings, Theme};
use ms_core::updates::{self, Memory};
use ms_core::view::{self, Live, Playing, Trouble};
use serde_json::{Map, Value, json};

const LONDON_DEC: &str = include_str!("../tests/fixtures/london-2026-12.json");
const LONDON_FEB: &str = include_str!("../tests/fixtures/london-2027-02.json");
const DUBAI_FEB: &str = include_str!("../tests/fixtures/dubai-2027-02.json");
const METHODS: &str = include_str!("../tests/fixtures/methods.json");

fn cache(body: &str) -> Cache {
    let a = api::parse(body).expect("fixture");
    let month = (a.days[0].date.year(), a.days[0].date.month());
    let saved = Utc.with_ymd_and_hms(month.0, month.1, 6, 8, 0, 0).unwrap();
    cache::apply(None, &Plan { months: vec![month], replace: true }, &Query { place: "london".into(), ..Query::default() }, vec![(month, a)], "Europe/London", None, saved).expect("cache")
}

fn at(c: &Cache, day: (i32, u32, u32), time: (u32, u32, u32)) -> DateTime<Utc> {
    let date = chrono::NaiveDate::from_ymd_opt(day.0, day.1, day.2).unwrap();
    instant(c.place.tz().unwrap(), date.and_hms_opt(time.0, time.1, time.2).unwrap())
}

fn feed(latest: &str, minimum: &str, notice: bool) -> Memory {
    let notice = if notice { r#"{"id":"n1","text":"Example notice text sent by MuslimSalat.","url":"https://muslimsalat.com/"}"# } else { "null" };
    let body = format!(r#"{{"data_version":"x","notice":{notice},"platforms":{{"windows":{{"latest":"{latest}","minimum":"{minimum}","store_url":"","message":""}}}}}}"#);
    Memory { feed: updates::parse(&body), ..Memory::default() }
}

fn main() {
    let mut s = Settings { first_run_done: true, ..Settings::default() };
    s.place = Some(Place { query: "london".into(), label: "London, UK".into() });
    s.saved_places = vec![s.place.clone().unwrap(), Place { query: "dubai".into(), label: "Dubai, United Arab Emirates".into() }];
    s.alerts.isha = Mode::Chime;
    let dec = cache(LONDON_DEC);
    let feb = cache(LONDON_FEB);
    let dubai = cache(DUBAI_FEB);
    let noon = at(&dec, (2026, 12, 6), (12, 24, 56));
    let mut all = Map::new();
    let mut add = |name: &str, s: &Settings, c: Option<&Cache>, memory: &Memory, live: Live, now: DateTime<Utc>| {
        let v = view::build(s, c, memory, &live, false, now);
        let update = memory.available("1.0.0").map(|_| "1.1.0");
        all.insert(name.into(), json!({
            "view": v, "settings": s, "now_ms": now.timestamp_millis(), "h24": false, "version": "1.0.0", "packaged": true,
            "support_enabled": true, "donate_url": ms_core::config::DONATE_URL, "site_url": ms_core::config::SITE_URL,
            "place_problem": null, "location_problem": null, "locating": false, "preview": null, "paused_until_ms": null,
            "startup": "on", "pinned": false, "update_version": update, "update_url": "", "checked_ms": now.timestamp_millis(),
        }));
    };
    let none = Memory::default();
    let dark = Settings { theme: Theme::Dark, ..s.clone() };
    let light = Settings { theme: Theme::Light, ..s.clone() };
    add("today", &light, Some(&dec), &none, Live::default(), noon);
    add("today-dark", &dark, Some(&dec), &none, Live::default(), noon);
    let mut ramadan = dark.clone();
    ramadan.alerts.isha = Mode::Adhan;
    ramadan.pill = true;
    add("ramadan", &ramadan, Some(&feb), &none, Live::default(), at(&feb, (2027, 2, 12), (16, 29, 40)));
    add("ramadan-dubai", &light, Some(&dubai), &none, Live::default(), at(&dubai, (2027, 2, 12), (3, 40, 0)));
    let dhuhr = at(&dec, (2026, 12, 6), (11, 57, 42));
    let playing = Playing { name: "Dhuhr".into(), time: "11:57 AM".into(), place: "London".into(), started_ms: (dhuhr - Duration::seconds(42)).timestamp_millis(), seconds: 203 };
    add("playing", &light, Some(&dec), &none, Live { playing: Some(playing), ..Live::default() }, dhuhr);
    add("offline", &light, Some(&dec), &none, Live { trouble: Some(Trouble::Offline), ..Live::default() }, noon + Duration::days(1));
    add("server", &dark, Some(&dec), &none, Live { trouble: Some(Trouble::Server), ..Live::default() }, noon);
    add("nodata", &light, None, &none, Live { trouble: Some(Trouble::Offline), ..Live::default() }, noon);
    add("loading", &dark, None, &none, Live { fetching: true, ..Live::default() }, noon);
    add("noplace", &Settings { theme: Theme::Light, ..Settings::default() }, None, &none, Live::default(), noon);
    add("update", &light, Some(&dec), &feed("1.1.0", "1.0.0", false), Live::default(), noon);
    add("required", &light, Some(&dec), &feed("1.1.0", "1.1.0", false), Live::default(), noon);
    add("notice", &dark, Some(&dec), &feed("1.0.0", "1.0.0", true), Live::default(), noon);
    add("fresh", &Settings { theme: Theme::Light, ..Settings::default() }, None, &none, Live::default(), noon);
    let methods: Value = serde_json::from_str(METHODS).expect("methods");
    println!("{}", json!({ "scenarios": all, "methods": methods }));
}
