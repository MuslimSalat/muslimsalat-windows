use chrono::{DateTime, Duration, LocalResult, NaiveDate, NaiveDateTime, TimeZone, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prayer {
    Fajr,
    Sunrise,
    Dhuhr,
    Asr,
    Maghrib,
    Isha,
}

impl Prayer {
    pub const ALL: [Prayer; 6] = [Prayer::Fajr, Prayer::Sunrise, Prayer::Dhuhr, Prayer::Asr, Prayer::Maghrib, Prayer::Isha];

    pub fn key(self) -> &'static str {
        match self {
            Prayer::Fajr => "fajr",
            Prayer::Sunrise => "sunrise",
            Prayer::Dhuhr => "dhuhr",
            Prayer::Asr => "asr",
            Prayer::Maghrib => "maghrib",
            Prayer::Isha => "isha",
        }
    }

    /// The name shown on a day: Friday's Dhuhr is Jumu'ah, Ramadan's Maghrib is also Iftar.
    pub fn label(self, friday: bool, ramadan: bool) -> &'static str {
        match self {
            Prayer::Fajr => "Fajr",
            Prayer::Sunrise => "Sunrise",
            Prayer::Dhuhr if friday => "Jumu\u{2019}ah",
            Prayer::Dhuhr => "Dhuhr",
            Prayer::Asr => "Asr",
            Prayer::Maghrib if ramadan => "Iftar \u{2014} Maghrib",
            Prayer::Maghrib => "Maghrib",
            Prayer::Isha => "Isha",
        }
    }

    /// Sunrise ends Fajr's time; it is not a prayer and never has an adhan.
    pub fn is_prayer(self) -> bool {
        self != Prayer::Sunrise
    }
}

/// One day at the place. Times are wall-clock times in the place's zone, already moved to the
/// day they really fall on (at high latitudes Maghrib or Isha can be after midnight).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub date: NaiveDate,
    pub fajr: NaiveDateTime,
    pub sunrise: NaiveDateTime,
    pub dhuhr: NaiveDateTime,
    pub asr: NaiveDateTime,
    pub maghrib: NaiveDateTime,
    pub isha: NaiveDateTime,
    pub imsak: Option<NaiveDateTime>,
    /// The calculated Hijri date of this day, as the API gives it.
    pub hijri: crate::hijri::Hijri,
}

impl Day {
    pub fn time(&self, p: Prayer) -> NaiveDateTime {
        match p {
            Prayer::Fajr => self.fajr,
            Prayer::Sunrise => self.sunrise,
            Prayer::Dhuhr => self.dhuhr,
            Prayer::Asr => self.asr,
            Prayer::Maghrib => self.maghrib,
            Prayer::Isha => self.isha,
        }
    }
}

/// What the server says about the place: its answer, never sent back as a setting.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlaceInfo {
    pub city: String,
    pub state: String,
    pub country: String,
    pub country_code: String,
    pub latitude: f64,
    pub longitude: f64,
    pub timezone: String,
    pub qibla: f64,
    pub method_id: String,
    pub method_name: String,
}

impl PlaceInfo {
    /// "city, state, country", without repeating a state that equals the city.
    pub fn label(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        for p in [&self.city, &self.state, &self.country] {
            let p = p.trim();
            if !p.is_empty() && !parts.iter().any(|q| q.eq_ignore_ascii_case(p)) {
                parts.push(p);
            }
        }
        parts.join(", ")
    }

    pub fn short_label(&self) -> &str {
        if self.city.trim().is_empty() { &self.country } else { &self.city }
    }

    pub fn tz(&self) -> Option<Tz> {
        self.timezone.parse().ok()
    }
}

/// A wall-clock time at the place as an instant. A time skipped by a clock change moves forward
/// an hour; a repeated one is the first of the two.
pub fn instant(tz: Tz, local: NaiveDateTime) -> DateTime<Utc> {
    match tz.from_local_datetime(&local) {
        LocalResult::Single(t) => t.with_timezone(&Utc),
        LocalResult::Ambiguous(first, _) => first.with_timezone(&Utc),
        LocalResult::None => match tz.from_local_datetime(&(local + Duration::hours(1))).earliest() {
            Some(t) => t.with_timezone(&Utc),
            None => Utc.from_utc_datetime(&local),
        },
    }
}
