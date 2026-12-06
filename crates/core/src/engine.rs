//! Turns the schedule and the clock into what to do now. It is asked every second and looks only
//! at the wall clock, so sleep, hibernation and a changed clock all come out the same: an alert
//! more than two minutes late is reported, never sounded.

use crate::config::{LATE_LIMIT_SECONDS, MISSED_LIMIT_HOURS};
use crate::model::Prayer;
use crate::schedule::{Alert, Kind, time_text};
use crate::settings::{Mode, Settings};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    /// Ids already dealt with, so that a clock set back calls nothing twice.
    pub fired: BTreeSet<String>,
    /// Nothing at or before this is reported: set at first use and when settings change.
    pub armed_from: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// On time: notify, and sound as the delivery says.
    Due(Alert),
    /// Too late to sound. One notice for all of them, naming the latest.
    Missed { latest: Alert, count: usize },
}

impl State {
    /// Forget what is behind: used when the place or the alert settings change.
    pub fn arm(&mut self, now: DateTime<Utc>) {
        self.armed_from = Some(now);
        self.fired.clear();
    }

    /// The earliest time an alert can still matter, to build the schedule from.
    pub fn horizon(&self, now: DateTime<Utc>) -> DateTime<Utc> {
        let oldest = now - Duration::hours(MISSED_LIMIT_HOURS);
        self.armed_from.map_or(now, |a| a.max(oldest))
    }

    /// After times were fetched again: what the new times put in the past is not a missed prayer.
    /// Anything still within the two minutes is left to be called.
    pub fn settle(&mut self, alerts: &[Alert], now: DateTime<Utc>) {
        let limit = now - Duration::seconds(LATE_LIMIT_SECONDS);
        self.fired.extend(alerts.iter().filter(|a| a.at < limit).map(|a| a.id.clone()));
    }

    /// `alerts` is the schedule from [`State::horizon`] on.
    pub fn tick(&mut self, alerts: &[Alert], now: DateTime<Utc>) -> Vec<Action> {
        let armed = *self.armed_from.get_or_insert(now);
        let mut actions = Vec::new();
        let mut missed: Vec<&Alert> = Vec::new();
        for a in alerts.iter().filter(|a| a.at <= now && a.at > armed) {
            if !self.fired.insert(a.id.clone()) {
                continue;
            }
            let late = now - a.at;
            if late <= Duration::seconds(LATE_LIMIT_SECONDS) {
                actions.push(Action::Due(a.clone()));
            } else if late <= Duration::hours(MISSED_LIMIT_HOURS) && matches!(a.kind, Kind::Prayer(p) if p != Prayer::Sunrise) {
                missed.push(a);
            }
        }
        if let Some(latest) = missed.iter().max_by_key(|a| a.at) {
            actions.insert(0, Action::Missed { latest: (*latest).clone(), count: missed.len() });
        }
        let old = (now - Duration::days(4)).date_naive();
        self.fired.retain(|id| id.get(..10).and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()).is_some_and(|d| d >= old));
        actions
    }
}

/// True when the clock moved in a way a running second hand cannot: the PC slept, or the clock
/// was changed. Sound left over from before is then stopped, and everything is checked again.
pub fn jumped(last: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    (now - last).num_seconds().abs() > 30
}

/// The notice for a missed prayer.
pub fn missed_message(latest: &Alert, count: usize, slept: bool, now: DateTime<Utc>, h24: bool) -> (String, String) {
    let title = format!("{} was at {}", latest.name(), time_text(latest.local, h24));
    let minutes = (now - latest.at).num_minutes();
    let ago = match minutes {
        m if m < 60 => format!("{m} minutes ago"),
        m if m < 120 => format!("1 h {} min ago", m - 60),
        m => format!("{} hours ago", m / 60),
    };
    let why = if slept { "Your PC was asleep" } else { "MuslimSalat was not running" };
    let more = match count {
        0 | 1 => String::new(),
        2 => " \u{b7} 1 earlier prayer too".to_string(),
        n => format!(" \u{b7} {} earlier prayers too", n - 1),
    };
    (title, format!("{why} \u{b7} {ago}{more}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sound {
    Adhan,
    Chime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Delivery {
    /// Played by the app itself.
    pub sound: Option<Sound>,
    /// The notification's own short Windows sound (the gentle reminder).
    pub toast_sound: bool,
    /// Ask Windows to show it through Do not disturb (the user must also allow that in Windows).
    pub urgent: bool,
}

/// How an alert reaches the user, given Do not disturb and the "pause sounds" switch.
pub fn delivery(alert: &Alert, s: &Settings, quiet: bool, paused: bool) -> Delivery {
    let held = paused || (quiet && !s.break_through);
    let sound = match alert.mode {
        Mode::Adhan if matches!(alert.kind, Kind::Prayer(p) if p.is_prayer()) => Some(Sound::Adhan),
        Mode::Chime => Some(Sound::Chime),
        _ => None,
    };
    Delivery {
        sound: sound.filter(|_| !held),
        toast_sound: matches!(alert.kind, Kind::Reminder(..)) && !held,
        urgent: s.break_through && !paused && sound == Some(Sound::Adhan),
    }
}
