//! The cache, updates, settings and what the screens are told.

mod common;

use chrono::Duration;
use common::*;
use ms_core::cache::{self, Plan};
use ms_core::geo;
use ms_core::schedule;
use ms_core::settings::{Mode, Place, Settings, Theme, TrayShows};
use ms_core::tray::{self, Face};
use ms_core::updates::{self, Memory, Offer};
use ms_core::view::{self, Live, RowState, Status, Trouble};
use std::cmp::Ordering;

#[test]
fn the_next_month_is_fetched_near_the_end() {
    assert_eq!(cache::wanted(date(2026, 12, 24)), [(2026, 12)]);
    assert_eq!(cache::wanted(date(2026, 12, 25)), [(2026, 12), (2027, 1)]);
}

#[test]
fn the_cache_refetches_when_something_changed() {
    let c = cache(LONDON_DEC);
    let (q, tz, today) = (query("x"), "Europe/London", date(2026, 12, 6));
    assert_eq!(cache::plan(Some(&c), &q, today, tz, Some("v1")), None);
    assert_eq!(cache::plan(Some(&c), &q, today, tz, None), None, "a failed version check changes nothing");
    let all = Plan { months: vec![(2026, 12)], replace: true };
    assert_eq!(cache::plan(None, &q, today, tz, None), Some(all.clone()));
    assert_eq!(cache::plan(Some(&c), &q, today, tz, Some("v2")), Some(all.clone()));
    assert_eq!(cache::plan(Some(&c), &q, today, "Asia/Dubai", Some("v1")), Some(all.clone()));
    assert_eq!(cache::plan(Some(&c), &query("dubai"), today, tz, Some("v1")), Some(all));
    assert_eq!(cache::plan(Some(&c), &q, date(2026, 12, 28), tz, Some("v1")), Some(Plan { months: vec![(2027, 1)], replace: false }));
}

#[test]
fn half_a_fetch_replaces_nothing() {
    let plan = Plan { months: vec![(2026, 12), (2027, 1)], replace: true };
    let one = vec![((2026, 12), answer(LONDON_DEC))];
    assert!(cache::apply(None, &plan, &query("x"), one, "Europe/London", None, utc(2026, 12, 28, 0, 0)).is_none());
}

#[test]
fn a_saved_cache_reads_back() {
    let c = cache(DUBAI_FEB);
    let again: cache::Cache = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
    assert_eq!(c, again);
}

fn memory(latest: &str, minimum: &str) -> Memory {
    let body = format!(
        r#"{{"data_revision":1,"data_version":"abc","notice":{{"id":"n1","text":"Hello"}},
            "platforms":{{"windows":{{"latest":"{latest}","minimum":"{minimum}","store_url":"","message":""}}}}}}"#
    );
    Memory { feed: updates::parse(&body), ..Memory::default() }
}

#[test]
fn versions_compare_as_numbers() {
    assert_eq!(updates::compare("1.10.0", "1.9.0"), Ordering::Greater);
    assert_eq!(updates::compare("1.0", "1.0.0"), Ordering::Equal);
    assert_eq!(updates::compare("0.9.9", "1.0.0"), Ordering::Less);
}

#[test]
fn a_server_without_the_feed_changes_nothing() {
    assert!(updates::parse(APPS_NOT_DEPLOYED).is_none());
    assert!(updates::parse("").is_none());
}

#[test]
fn notices_and_updates_are_offered_once() {
    let mut m = memory("1.1.0", "1.0.0");
    assert!(m.required("1.0.0").is_none());
    assert!(matches!(m.quiet_offer("1.0.0"), Some(Offer::Notice { .. })));
    m.seen_notice = Some("n1".into());
    assert!(matches!(m.quiet_offer("1.0.0"), Some(Offer::Available { .. })));
    m.dismissed_version = Some("1.1.0".into());
    assert!(m.quiet_offer("1.0.0").is_none());
    assert!(m.quiet_offer("1.1.0").is_none());
}

#[test]
fn a_required_update_asks_but_blocks_nothing() {
    let (c, m) = (cache(LONDON_DEC), memory("2.0.0", "2.0.0"));
    let s = chosen();
    let now = at(&c, 2026, 12, 6, 12, 25);
    let v = view::build(&s, Some(&c), &m, &Live::default(), false, now);
    assert_eq!(v.banner.unwrap().kind, "required");
    assert_eq!((v.status, v.rows.len()), (Status::Ready, 6));
    assert_eq!(schedule::between(&c, &s, now, now + Duration::hours(2)).len(), 1);
}

#[test]
fn defaults_follow_the_spec() {
    let s = Settings::default();
    assert_eq!((s.reminder_minutes, s.suhoor_minutes, s.imsak_alert, s.hijri_adjust), (0, 30, true, 0));
    assert_eq!((s.theme, s.tray_shows, s.launch_at_login, s.break_through), (Theme::System, TrayShows::Countdown, true, false));
    assert_eq!((s.alerts.fajr, s.alerts.sunrise), (Mode::Adhan, Mode::Off));
    assert!(s.query().is_none());
    let q = chosen().query().unwrap();
    assert_eq!((q.method, q.asr), (None, None), "the server picks the local mosque");
}

#[test]
fn old_or_edited_settings_files_still_open() {
    let mut s: Settings = serde_json::from_str(r#"{"volume":400,"suhoor_minutes":7,"alerts":{"sunrise":"adhan"},"unknown":1}"#).unwrap();
    s.normalise();
    assert_eq!((s.volume, s.suhoor_minutes, s.alerts.sunrise, s.alerts.isha), (100, 30, Mode::Silent, Mode::Adhan));
}

#[test]
fn only_changes_that_move_alerts_rearm() {
    let s = chosen();
    assert!(!s.rearms(&Settings { volume: 10, theme: Theme::Dark, ..s.clone() }));
    assert!(s.rearms(&Settings { reminder_minutes: 5, ..s.clone() }));
    assert!(s.rearms(&Settings { place: None, ..s.clone() }));
}

#[test]
fn a_small_move_keeps_the_mosque() {
    assert_eq!(geo::moved(Some("51.5074,-0.1278"), 51.52, -0.13), None);
    assert_eq!(geo::moved(Some("51.5074,-0.1278"), 53.4808, -2.2426).as_deref(), Some("53.4808,-2.2426"));
    assert_eq!(geo::moved(None, 25.2048, 55.2708).as_deref(), Some("25.2048,55.2708"));
    assert_eq!(geo::moved(Some("london"), 51.5, -0.12).as_deref(), Some("51.5000,-0.1200"));
}

fn chosen() -> Settings {
    Settings { place: Some(Place { query: "x".into(), label: "London, UK".into() }), ..Settings::default() }
}

fn show(body: &str, s: &Settings, y: i32, m: u32, d: u32, h: u32, min: u32) -> (view::View, chrono::DateTime<chrono::Utc>) {
    let c = cache(body);
    let now = at(&c, y, m, d, h, min);
    (view::build(s, Some(&c), &Memory::default(), &Live::default(), false, now), now)
}

#[test]
fn the_flyout_shows_what_is_now_and_next() {
    let (v, now) = show(LONDON_DEC, &chosen(), 2026, 12, 6, 12, 25);
    let next = v.next.clone().unwrap();
    assert_eq!((next.name.as_str(), next.time.as_str(), next.tomorrow), ("Asr", "1:37 PM", false));
    use RowState::*;
    assert_eq!(v.rows.iter().map(|r| r.state).collect::<Vec<_>>(), [Past, Past, Now, Next, Upcoming, Upcoming]);
    assert_eq!(v.times_by, "Times: Regent's Park Mosque (London Central Mosque)");
    assert_eq!(v.qibla_words, "east-south-east");
    assert_eq!(view::tooltip(&v, now), "Asr in 1 h 12 min \u{b7} 1:37 PM\nLondon \u{b7} 26 Jumada al-Akhirah");
}

#[test]
fn after_sunrise_nothing_is_now_and_after_isha_comes_tomorrows_fajr() {
    let (v, _) = show(LONDON_DEC, &chosen(), 2026, 12, 6, 9, 0);
    assert!(v.rows.iter().all(|r| r.state != RowState::Now));
    let (v, _) = show(LONDON_DEC, &chosen(), 2026, 12, 6, 20, 0);
    let next = v.next.unwrap();
    assert_eq!((next.name.as_str(), next.tomorrow), ("Fajr", true));
}

#[test]
fn ramadan_adds_its_rows() {
    let (v, _) = show(DUBAI_FEB, &chosen(), 2027, 2, 12, 12, 0);
    assert_eq!(v.rows.iter().map(|r| r.key).collect::<Vec<_>>()[..3], ["suhoor", "imsak", "fajr"]);
    assert_eq!(v.ramadan.unwrap().day, 5);
    let (v, _) = show(LONDON_FEB, &chosen(), 2027, 2, 12, 12, 0);
    assert_eq!(v.rows[1].name, "Fajr \u{b7} Imsak");
    assert_eq!(v.rows.iter().filter(|r| r.name.contains("Iftar")).count(), 1);
    assert_eq!(v.rows.iter().filter(|r| r.key == "maghrib").count(), 1);
}

#[test]
fn without_times_or_a_network_it_says_so() {
    let s = chosen();
    let none = view::build(&Settings::default(), None, &Memory::default(), &Live::default(), false, utc(2026, 12, 6, 12, 0));
    assert_eq!(none.status, Status::NoPlace);
    let live = Live { trouble: Some(Trouble::Offline), ..Live::default() };
    let empty = view::build(&s, None, &Memory::default(), &live, false, utc(2026, 12, 6, 12, 0));
    assert_eq!((empty.status, empty.banner.unwrap().kind), (Status::NoData, "error"));
    let c = cache(LONDON_DEC);
    let saved = view::build(&s, Some(&c), &Memory::default(), &live, false, utc(2026, 12, 7, 12, 0));
    assert_eq!(saved.banner.unwrap().body, "Using times saved on 6 December. Alerts still work until 31 December.");
    let moved = Settings { place: Some(Place { query: "dubai".into(), label: "Dubai".into() }), ..s.clone() };
    let old = view::build(&moved, Some(&c), &Memory::default(), &live, false, utc(2026, 12, 7, 12, 0));
    assert!(old.banner.unwrap().body.ends_with("still for London."));
}

#[test]
fn the_tray_has_room_for_two_characters() {
    let face = |s| tray::face(TrayShows::Countdown, Some(s), false, false);
    assert_eq!(face(72 * 60), Face::Hours(1));
    assert_eq!(face(59 * 60), Face::Minutes(59));
    assert_eq!(face(59 * 60 + 1), Face::Hours(1));
    assert_eq!(face(15 * 60), Face::Soon(15));
    assert_eq!(face(1), Face::Soon(1));
    assert_eq!(tray::face(TrayShows::Icon, Some(60), false, false), Face::Mark);
    assert_eq!(tray::face(TrayShows::Countdown, Some(60), true, false), Face::Adhan);
    assert_eq!(tray::face(TrayShows::Countdown, None, false, false), Face::Alert);
    assert_eq!(tray::face(TrayShows::Countdown, Some(60), false, true), Face::Paused);
}
