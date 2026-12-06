//! The settings of SPEC §4, with their defaults. Unknown or missing fields fall back to the
//! default, so an older settings file still opens.

use crate::api::Query;
use crate::model::Prayer;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AsrChoice {
    Shafi,
    Hanafi,
}

impl AsrChoice {
    pub fn param(self) -> &'static str {
        match self {
            AsrChoice::Shafi => "shafi",
            AsrChoice::Hanafi => "hanafi",
        }
    }
}

/// How a prayer calls. A PC cannot vibrate, so that mode of the spec is not offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Adhan,
    Chime,
    Silent,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrayShows {
    Countdown,
    /// The next prayer's name and time: a tray icon cannot hold them, so this uses the pill.
    NameTime,
    Icon,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// A city name or "lat,lng".
    pub query: String,
    /// "city, state, country" as the server answered.
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub fajr: Mode,
    pub sunrise: Mode,
    pub dhuhr: Mode,
    pub asr: Mode,
    pub maghrib: Mode,
    pub isha: Mode,
}

impl Default for Alerts {
    fn default() -> Self {
        Alerts { fajr: Mode::Adhan, sunrise: Mode::Off, dhuhr: Mode::Adhan, asr: Mode::Adhan, maghrib: Mode::Adhan, isha: Mode::Adhan }
    }
}

impl Alerts {
    pub fn get(&self, p: Prayer) -> Mode {
        let m = match p {
            Prayer::Fajr => self.fajr,
            Prayer::Sunrise => self.sunrise,
            Prayer::Dhuhr => self.dhuhr,
            Prayer::Asr => self.asr,
            Prayer::Maghrib => self.maghrib,
            Prayer::Isha => self.isha,
        };
        // Sunrise is silent or nothing, whatever a settings file says.
        if p == Prayer::Sunrise && m != Mode::Off { Mode::Silent } else { m }
    }

    pub fn set(&mut self, p: Prayer, m: Mode) {
        let slot = match p {
            Prayer::Fajr => &mut self.fajr,
            Prayer::Sunrise => &mut self.sunrise,
            Prayer::Dhuhr => &mut self.dhuhr,
            Prayer::Asr => &mut self.asr,
            Prayer::Maghrib => &mut self.maghrib,
            Prayer::Isha => &mut self.isha,
        };
        *slot = if p == Prayer::Sunrise && m != Mode::Off { Mode::Silent } else { m };
    }

    /// "Set all": the five prayers, not Sunrise.
    pub fn set_all(&mut self, m: Mode) {
        for p in Prayer::ALL.into_iter().filter(|p| p.is_prayer()) {
            self.set(p, m);
        }
    }
}

pub const SUHOOR_CHOICES: [u32; 5] = [0, 15, 30, 45, 60];
pub const REMINDER_CHOICES: [u32; 6] = [0, 5, 10, 15, 20, 30];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub first_run_done: bool,
    /// Follow the device's location.
    pub auto_location: bool,
    pub place: Option<Place>,
    pub saved_places: Vec<Place>,
    pub method: Option<String>,
    pub asr: Option<AsrChoice>,
    pub alerts: Alerts,
    /// Minutes before each prayer; 0 = off.
    pub reminder_minutes: u32,
    /// 0 to 100.
    pub volume: u32,
    pub break_through: bool,
    /// Minutes before Imsak; 0 = off.
    pub suhoor_minutes: u32,
    pub imsak_alert: bool,
    /// -2 to +2 days.
    pub hijri_adjust: i32,
    /// `None` follows Windows.
    pub time_24h: Option<bool>,
    pub theme: Theme,
    pub tray_shows: TrayShows,
    pub pill: bool,
    pub pill_position: Option<(i32, i32)>,
    pub launch_at_login: bool,
    pub keep_notifications_on_quit: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            first_run_done: false,
            auto_location: false,
            place: None,
            saved_places: Vec::new(),
            method: None,
            asr: None,
            alerts: Alerts::default(),
            reminder_minutes: 0,
            volume: 70,
            break_through: false,
            suhoor_minutes: 30,
            imsak_alert: true,
            hijri_adjust: 0,
            time_24h: None,
            theme: Theme::System,
            tray_shows: TrayShows::Countdown,
            pill: false,
            pill_position: None,
            launch_at_login: true,
            keep_notifications_on_quit: true,
        }
    }
}

impl Settings {
    /// Brings values from a hand-edited or older file back into range.
    pub fn normalise(&mut self) {
        self.volume = self.volume.min(100);
        self.hijri_adjust = self.hijri_adjust.clamp(-2, 2);
        if !SUHOOR_CHOICES.contains(&self.suhoor_minutes) {
            self.suhoor_minutes = 30;
        }
        if !REMINDER_CHOICES.contains(&self.reminder_minutes) {
            self.reminder_minutes = 0;
        }
        let sunrise = self.alerts.get(Prayer::Sunrise);
        self.alerts.set(Prayer::Sunrise, sunrise);
    }

    pub fn query(&self) -> Option<Query> {
        self.place.as_ref().map(|p| Query { place: p.query.clone(), method: self.method.clone(), asr: self.asr })
    }

    /// Adds a place to the saved list once, newest first.
    pub fn save_place(&mut self, place: Place) {
        self.saved_places.retain(|p| !p.label.eq_ignore_ascii_case(&place.label));
        self.saved_places.insert(0, place);
        self.saved_places.truncate(12);
    }

    /// True when a change moves which alerts are due, so that nothing already past is reported.
    pub fn rearms(&self, new: &Settings) -> bool {
        self.query() != new.query()
            || self.alerts != new.alerts
            || self.reminder_minutes != new.reminder_minutes
            || self.suhoor_minutes != new.suhoor_minutes
            || self.imsak_alert != new.imsak_alert
            || self.hijri_adjust != new.hijri_adjust
    }
}
