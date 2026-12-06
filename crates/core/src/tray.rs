//! What the notification-area icon shows. It has room for two characters.

use crate::settings::TrayShows;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    /// Minutes left, under an hour.
    Minutes(u32),
    /// Whole hours left.
    Hours(u32),
    /// The last 15 minutes: a gold badge.
    Soon(u32),
    /// The adhan is playing: a stop square.
    Adhan,
    /// The plain mark.
    Mark,
    /// Sounds paused: the mark, struck through.
    Paused,
    /// No times at all: the mark with a warning.
    Alert,
}

pub fn face(shows: TrayShows, seconds_left: Option<i64>, playing: bool, paused: bool) -> Face {
    if playing {
        return Face::Adhan;
    }
    let Some(s) = seconds_left else { return Face::Alert };
    if paused {
        return Face::Paused;
    }
    if shows != TrayShows::Countdown {
        return Face::Mark;
    }
    // Rounded up: "1" until the minute is over.
    let minutes = u32::try_from((s.max(0) + 59) / 60).unwrap_or(u32::MAX).max(1);
    match minutes {
        m if m <= 15 => Face::Soon(m),
        m if m < 60 => Face::Minutes(m),
        m => Face::Hours(m / 60),
    }
}
