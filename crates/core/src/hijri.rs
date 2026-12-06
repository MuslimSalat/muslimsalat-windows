use serde::{Deserialize, Serialize};

pub const RAMADAN: u32 = 9;

const MONTHS: [&str; 12] = [
    "Muharram", "Safar", "Rabi\u{2019} al-Awwal", "Rabi\u{2019} al-Thani", "Jumada al-Ula", "Jumada al-Akhirah",
    "Rajab", "Sha\u{2019}ban", "Ramadan", "Shawwal", "Dhu al-Qi\u{2019}dah", "Dhu al-Hijjah",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hijri {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

impl Hijri {
    /// Reads the API's "1448-09-01".
    pub fn parse(s: &str) -> Option<Hijri> {
        let mut it = s.trim().split('-');
        let year = it.next()?.parse().ok()?;
        let month: u32 = it.next()?.parse().ok()?;
        let day: u32 = it.next()?.parse().ok()?;
        ((1..=12).contains(&month) && (1..=30).contains(&day)).then_some(Hijri { year, month, day })
    }

    pub fn month_name(self) -> &'static str {
        MONTHS[(self.month.clamp(1, 12) - 1) as usize]
    }

    /// "26 Jumada al-Akhirah 1448"
    pub fn long(self) -> String {
        format!("{} {} {}", self.day, self.month_name(), self.year)
    }

    pub fn is_ramadan(self) -> bool {
        self.month == RAMADAN
    }

    /// Shifts by a few days when the neighbouring day is not at hand, taking months as 30 and
    /// 29 days in turn. Only used at the edges of the cache.
    pub fn shifted(self, days: i32) -> Hijri {
        let len = |m: u32| if m % 2 == 1 { 30 } else { 29 };
        let mut h = self;
        let mut d = h.day as i32 + days;
        while d < 1 {
            if h.month == 1 {
                h.month = 12;
                h.year -= 1;
            } else {
                h.month -= 1;
            }
            d += len(h.month);
        }
        while d > len(h.month) {
            d -= len(h.month);
            if h.month == 12 {
                h.month = 1;
                h.year += 1;
            } else {
                h.month += 1;
            }
        }
        h.day = d as u32;
        h
    }
}
