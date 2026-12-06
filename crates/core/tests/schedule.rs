//! Reading the API, time zones, Ramadan and which alerts a day has.

mod common;

use chrono::{Duration, Timelike};
use common::*;
use ms_core::api::{self, Query};
use ms_core::engine::{self, Sound};
use ms_core::model::{Prayer, instant};
use ms_core::schedule::{self, Alert, Kind};
use ms_core::settings::{AsrChoice, Mode, Settings};

fn day(c: &ms_core::cache::Cache, s: &Settings, y: i32, m: u32, d: u32) -> Vec<Alert> {
    schedule::between(c, s, at(c, y, m, d, 0, 0), at(c, y, m, d, 23, 59))
}

fn ids(alerts: &[Alert]) -> Vec<&str> {
    alerts.iter().map(|a| &a.id[11..]).collect()
}

#[test]
fn reads_a_month_from_the_api() {
    let a = answer(LONDON_DEC);
    assert_eq!(a.days.len(), 26);
    assert_eq!(a.days[0].date, date(2026, 12, 6));
    assert_eq!(a.days[0].hijri.long(), "26 Jumada al-Akhirah 1448");
    assert_eq!(a.place.timezone, "Europe/London");
    assert_eq!(a.place.method_name, "Regent's Park Mosque (London Central Mosque)");
    assert_eq!(a.days[0].asr.time().hour(), 13);
}

#[test]
fn an_unknown_place_is_not_found() {
    assert!(matches!(api::parse(NOT_FOUND), Err(api::Error::PlaceNotFound(_))));
    assert!(matches!(api::parse("<html>"), Err(api::Error::Bad(_))));
}

#[test]
fn method_and_asr_are_sent_only_when_picked() {
    let auto = api::month_url("https://x", &query("New York"), 2026, 12);
    assert_eq!(auto, "https://x/New%20York/monthly.json?ramadan=1&date=2026-12-01");
    let picked = Query { place: "51.5074,-0.1278".into(), method: Some("5".into()), asr: Some(AsrChoice::Hanafi) };
    assert_eq!(api::month_url("https://x", &picked, 2027, 1), "https://x/51.5074,-0.1278/monthly.json?ramadan=1&date=2027-01-01&method=5&asr=hanafi");
    assert!(!api::search_url("https://x", &query("..")).contains("/../"));
}

#[test]
fn every_day_is_in_order_even_past_midnight() {
    for body in [LONDON_DEC, LONDON_FEB, DUBAI_FEB, OSLO_JUN, REYKJAVIK_JUN] {
        for d in answer(body).days {
            let t = Prayer::ALL.map(|p| d.time(p));
            assert!(t.windows(2).all(|w| w[0] < w[1]), "{}: {t:?}", d.date);
            assert!(d.imsak.is_none_or(|i| i <= d.fajr));
        }
    }
    let r = answer(REYKJAVIK_JUN);
    assert_eq!(r.days[0].isha.date(), date(2027, 6, 2));
    assert!(r.days.iter().any(|d| d.maghrib.date() > d.date), "a Maghrib after midnight");
}

#[test]
fn times_are_instants_in_the_places_own_zone() {
    let london = cache(LONDON_DEC);
    assert_eq!(day(&london, &Settings::default(), 2026, 12, 6)[0].at, utc(2026, 12, 6, 6, 5));
    let dubai = cache(DUBAI_FEB);
    let fajr = day(&dubai, &Settings::default(), 2027, 2, 12).into_iter().find(|a| a.id.ends_with(".fajr")).unwrap();
    assert_eq!(fajr.at, utc(2027, 2, 12, 1, 38));
    let oslo = cache(OSLO_JUN);
    let dhuhr = day(&oslo, &Settings::default(), 2027, 6, 1).into_iter().find(|a| a.id.ends_with(".dhuhr")).unwrap();
    assert_eq!(dhuhr.at, utc(2027, 6, 1, 11, 15));
}

#[test]
fn clock_changes_neither_lose_nor_double_a_time() {
    let tz: chrono_tz::Tz = "Europe/London".parse().unwrap();
    let skipped = date(2027, 3, 28).and_hms_opt(1, 30, 0).unwrap();
    assert_eq!(instant(tz, skipped), utc(2027, 3, 28, 1, 30));
    let twice = date(2027, 10, 31).and_hms_opt(1, 30, 0).unwrap();
    assert_eq!(instant(tz, twice), utc(2027, 10, 31, 0, 30));
}

#[test]
fn the_default_day_has_the_five_prayers_and_no_sunrise() {
    let c = cache(LONDON_DEC);
    assert_eq!(ids(&day(&c, &Settings::default(), 2026, 12, 6)), ["fajr", "dhuhr", "asr", "maghrib", "isha"]);
    let mut s = Settings::default();
    s.alerts.set(Prayer::Sunrise, Mode::Adhan);
    let all = day(&c, &s, 2026, 12, 6);
    assert_eq!(all[1].kind, Kind::Prayer(Prayer::Sunrise));
    assert_eq!(all[1].mode, Mode::Silent, "Sunrise never calls");
}

#[test]
fn reminders_come_before_the_five_prayers() {
    let c = cache(LONDON_DEC);
    let mut s = Settings { reminder_minutes: 10, ..Settings::default() };
    s.alerts.set(Prayer::Isha, Mode::Off);
    s.alerts.set(Prayer::Sunrise, Mode::Silent);
    let all = day(&c, &s, 2026, 12, 6);
    assert_eq!(ids(&all), ["fajr.pre", "fajr", "sunrise", "dhuhr.pre", "dhuhr", "asr.pre", "asr", "maghrib.pre", "maghrib"]);
    assert_eq!(all[5].message("London", false, false), ("Asr in 10 minutes".into(), "1:37 PM \u{b7} London".into()));
    assert_eq!(engine::delivery(&all[5], &s, false, false).sound, None);
}

#[test]
fn fridays_dhuhr_is_jumuah() {
    let c = cache(LONDON_DEC);
    let friday = day(&c, &Settings::default(), 2026, 12, 11);
    assert_eq!(friday[1].name(), "Jumu\u{2019}ah");
    assert_eq!(day(&c, &Settings::default(), 2026, 12, 10)[1].name(), "Dhuhr");
}

#[test]
fn ramadan_starts_with_the_ninth_month_and_follows_the_adjustment() {
    let c = cache(LONDON_FEB);
    let s = Settings::default();
    assert!(day(&c, &s, 2027, 2, 7).iter().all(|a| a.ramadan.is_none()));
    let first = day(&c, &s, 2027, 2, 8);
    assert!(first.iter().all(|a| a.ramadan == Some(1)));
    assert_eq!(ids(&first), ["suhoor", "fajr", "dhuhr", "asr", "maghrib", "isha"]);
    let early = Settings { hijri_adjust: 1, ..Settings::default() };
    assert_eq!(day(&c, &early, 2027, 2, 7)[0].ramadan, Some(1));
    let late = Settings { hijri_adjust: -1, ..Settings::default() };
    assert!(day(&c, &late, 2027, 2, 8)[0].ramadan.is_none());
}

#[test]
fn iftar_is_the_maghrib_alert_and_there_is_only_one() {
    let c = cache(LONDON_FEB);
    let s = Settings::default();
    let all = day(&c, &s, 2027, 2, 8);
    let maghrib = all.iter().find(|a| a.kind == Kind::Prayer(Prayer::Maghrib)).unwrap();
    assert_eq!(all.iter().filter(|a| a.at == maghrib.at).count(), 1);
    assert_eq!(maghrib.name(), "Iftar \u{2014} Maghrib");
    assert_eq!(maghrib.message("London", false, true), ("Iftar \u{2014} Maghrib \u{b7} 5:05 PM".into(), "Time to break your fast \u{b7} Ramadan 1".into()));
    assert_eq!(engine::delivery(maghrib, &s, false, false).sound, Some(Sound::Adhan));
}

#[test]
fn imsak_equal_to_fajr_makes_one_alert_not_two() {
    let c = cache(LONDON_FEB);
    let all = day(&c, &Settings::default(), 2027, 2, 12);
    assert!(all.iter().all(|a| a.kind != Kind::Imsak));
    let suhoor = &all[0];
    assert_eq!(suhoor.local.format("%H:%M").to_string(), "05:10", "30 minutes before Fajr");
    assert_eq!(suhoor.message("London", false, false), ("Suhoor ends in 30 minutes".into(), "Fajr 5:40 AM".into()));
}

#[test]
fn imsak_of_its_own_is_a_chime_between_suhoor_and_fajr() {
    let c = cache(DUBAI_FEB);
    let s = Settings::default();
    let all = day(&c, &s, 2027, 2, 12);
    assert_eq!(ids(&all)[..3], ["suhoor", "imsak", "fajr"]);
    assert_eq!(all[0].local.format("%H:%M").to_string(), "04:58");
    assert_eq!(all[1].local.format("%H:%M").to_string(), "05:28");
    for a in &all[..2] {
        assert_eq!(engine::delivery(a, &s, false, false).sound, Some(Sound::Chime), "never an adhan");
    }
    let off = Settings { imsak_alert: false, suhoor_minutes: 0, ..Settings::default() };
    assert_eq!(ids(&day(&c, &off, 2027, 2, 12))[0], "fajr");
    assert!(day(&c, &s, 2027, 2, 7).iter().all(|a| !matches!(a.kind, Kind::Imsak | Kind::Suhoor(_))), "only in Ramadan");
}

#[test]
fn never_two_alerts_at_one_moment_and_fajr_wins() {
    let s = Settings { reminder_minutes: 30, ..Settings::default() };
    for body in [OSLO_JUN, REYKJAVIK_JUN, DUBAI_FEB, LONDON_FEB] {
        let c = cache(body);
        let first = c.days().next().unwrap().date;
        let from = at(&c, 2027, first.format("%m").to_string().parse().unwrap(), 1, 0, 0) - Duration::days(1);
        let all = schedule::between(&c, &s, from, from + Duration::days(40));
        assert!(all.windows(2).all(|w| w[0].at < w[1].at));
    }
    let c = cache(OSLO_JUN);
    let days: Vec<_> = c.days().cloned().collect();
    let meeting: Vec<_> = days.windows(2).filter(|w| w[0].isha == w[1].fajr).collect();
    assert!(!meeting.is_empty(), "the fixture has an Isha that meets the next Fajr");
    let tz = c.place.tz().unwrap();
    for w in meeting {
        let moment = instant(tz, w[1].fajr);
        let there: Vec<_> = schedule::between(&c, &Settings::default(), moment - Duration::minutes(1), moment);
        assert_eq!(there.len(), 1);
        assert_eq!(there[0].kind, Kind::Prayer(Prayer::Fajr));
    }
}

#[test]
fn do_not_disturb_holds_sound_unless_allowed() {
    let c = cache(LONDON_DEC);
    let s = Settings::default();
    let asr = day(&c, &s, 2026, 12, 6).remove(2);
    assert_eq!(engine::delivery(&asr, &s, true, false).sound, None);
    let through = Settings { break_through: true, ..Settings::default() };
    let d = engine::delivery(&asr, &through, true, false);
    assert_eq!((d.sound, d.urgent), (Some(Sound::Adhan), true));
    let paused = engine::delivery(&asr, &through, false, true);
    assert_eq!((paused.sound, paused.urgent), (None, false));
}

#[test]
fn reads_the_list_of_methods() {
    let list = api::parse_methods(METHODS).unwrap();
    assert!(list.len() > 20);
    assert!(list.iter().all(|m| !m.id.is_empty() && !m.name.is_empty()));
    assert!(list[0].settings.iter().any(|s| s.label == "Fajr"));
}
