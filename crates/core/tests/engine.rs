//! What happens as the clock runs, jumps, or the PC sleeps.

mod common;

use chrono::{DateTime, Duration, Utc};
use common::*;
use ms_core::cache::Cache;
use ms_core::engine::{Action, State, missed_message};
use ms_core::schedule;
use ms_core::settings::Settings;

/// One look at the clock, the way the app does it.
fn tick(state: &mut State, c: &Cache, s: &Settings, now: DateTime<Utc>) -> Vec<Action> {
    let alerts = schedule::between(c, s, state.horizon(now), now);
    state.tick(&alerts, now)
}

fn armed(c: &Cache, h: u32, m: u32) -> State {
    let mut state = State::default();
    state.arm(at(c, 2026, 12, 6, h, m));
    state
}

fn told(actions: &[Action]) -> Vec<String> {
    actions
        .iter()
        .map(|a| match a {
            Action::Due(a) => format!("due {}", &a.id[11..]),
            Action::Missed { latest, count } => format!("missed {} x{count}", &latest.id[11..]),
        })
        .collect()
}

#[test]
fn fires_once_on_time() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 11, 0);
    assert!(tick(&mut state, &c, &s, at(&c, 2026, 12, 6, 11, 56)).is_empty());
    let noon = at(&c, 2026, 12, 6, 11, 57);
    assert_eq!(told(&tick(&mut state, &c, &s, noon)), ["due dhuhr"]);
    assert!(tick(&mut state, &c, &s, noon + Duration::seconds(1)).is_empty());
}

#[test]
fn two_minutes_late_still_calls_and_a_second_more_only_notifies() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let noon = at(&c, 2026, 12, 6, 11, 57);
    let mut state = armed(&c, 11, 0);
    assert_eq!(told(&tick(&mut state, &c, &s, noon + Duration::seconds(120))), ["due dhuhr"]);
    let mut state = armed(&c, 11, 0);
    assert_eq!(told(&tick(&mut state, &c, &s, noon + Duration::seconds(121))), ["missed dhuhr x1"]);
}

#[test]
fn waking_up_reports_the_missed_prayers_once() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 11, 0);
    let wake = at(&c, 2026, 12, 6, 16, 30);
    let actions = tick(&mut state, &c, &s, wake);
    assert_eq!(told(&actions), ["missed maghrib x3"]);
    assert!(tick(&mut state, &c, &s, wake + Duration::seconds(1)).is_empty());
    let Action::Missed { latest, count } = &actions[0] else { panic!() };
    assert_eq!(
        missed_message(latest, *count, true, wake, false),
        ("Maghrib was at 3:55 PM".into(), "Your PC was asleep \u{b7} 35 minutes ago \u{b7} 2 earlier prayers too".into())
    );
}

#[test]
fn waking_right_at_a_prayer_calls_it_and_reports_the_rest() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 11, 0);
    assert_eq!(told(&tick(&mut state, &c, &s, at(&c, 2026, 12, 6, 15, 56))), ["missed asr x2", "due maghrib"]);
}

#[test]
fn days_asleep_report_only_the_last_half_day() {
    let (c, s) = (cache(LONDON_DEC), Settings { reminder_minutes: 10, ..Settings::default() });
    let mut state = armed(&c, 11, 0);
    // Two days later at 17:00: only that day's Fajr, Dhuhr, Asr and Maghrib are within 12 hours.
    assert_eq!(told(&tick(&mut state, &c, &s, at(&c, 2026, 12, 8, 17, 0))), ["missed maghrib x4"]);
}

#[test]
fn a_clock_set_back_calls_nothing_twice() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 13, 0);
    let asr = at(&c, 2026, 12, 6, 13, 37);
    assert_eq!(told(&tick(&mut state, &c, &s, asr)), ["due asr"]);
    assert!(tick(&mut state, &c, &s, asr - Duration::minutes(10)).is_empty());
    assert!(tick(&mut state, &c, &s, asr).is_empty());
}

#[test]
fn a_clock_jumping_forward_is_treated_like_waking_up() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 13, 0);
    assert!(tick(&mut state, &c, &s, at(&c, 2026, 12, 6, 13, 1)).is_empty());
    assert_eq!(told(&tick(&mut state, &c, &s, at(&c, 2026, 12, 6, 14, 30))), ["missed asr x1"]);
}

#[test]
fn changing_the_settings_does_not_report_what_is_already_past() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 12, 0);
    assert!(tick(&mut state, &c, &s, at(&c, 2026, 12, 6, 12, 0)).is_empty());
    let mut fresh = State::default();
    assert!(tick(&mut fresh, &c, &s, at(&c, 2026, 12, 6, 15, 0)).is_empty(), "first use reports nothing");
}

#[test]
fn what_was_dealt_with_is_forgotten_after_a_few_days() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 0, 0);
    let mut now = at(&c, 2026, 12, 6, 0, 0);
    while now < at(&c, 2026, 12, 20, 0, 0) {
        tick(&mut state, &c, &s, now);
        now += Duration::minutes(1);
    }
    assert!(!state.fired.is_empty() && state.fired.len() <= 30, "{}", state.fired.len());
}

#[test]
fn new_times_from_the_server_report_nothing_as_missed() {
    let (c, s) = (cache(LONDON_DEC), Settings::default());
    let mut state = armed(&c, 11, 0);
    let now = at(&c, 2026, 12, 6, 13, 38);
    let all = schedule::between(&c, &s, state.horizon(now), now);
    state.settle(&all, now);
    assert_eq!(told(&state.tick(&all, now)), ["due asr"], "a call still within two minutes is kept");
}

#[test]
fn a_jump_of_the_clock_is_noticed() {
    let t = utc(2026, 12, 6, 12, 0);
    assert!(!ms_core::engine::jumped(t, t + Duration::seconds(2)));
    assert!(ms_core::engine::jumped(t, t + Duration::minutes(3)));
    assert!(ms_core::engine::jumped(t, t - Duration::hours(1)));
}
