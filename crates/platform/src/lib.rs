//! What MuslimSalat asks of Windows: notifications, quiet hours, location, start-up and the
//! Store. Elsewhere (development on another system) harmless stand-ins answer.

/// A notification. Its sound, if any, is only the short Windows one: the adhan and the chime are
/// played by the app, so that Stop really stops them.
#[derive(Debug, Clone, Default)]
pub struct Toast {
    /// Replaces an earlier notification with the same tag.
    pub tag: String,
    pub title: String,
    pub body: String,
    /// Ask to be shown through Do not disturb.
    pub urgent: bool,
    pub sound: bool,
    /// Offer "Stop adhan". Closing the notification stops it too.
    pub stop: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The notification was clicked: stop sound and open the flyout.
    Open,
    /// "Stop adhan", or the user closed the notification.
    Stop,
}

pub type Events = Box<dyn Fn(Event) + Send + Sync>;

/// A notification handed to Windows ahead of time, for when the app has been quit.
#[derive(Debug, Clone)]
pub struct Backup {
    pub tag: String,
    pub title: String,
    pub body: String,
    pub at_unix_ms: i64,
    /// Sound the short takbir clip with it.
    pub takbir: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocateError {
    /// Location is off for this app or for the whole PC.
    Denied,
    Unavailable(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Startup {
    On,
    Off,
    /// Switched off in Task Manager or Settings: only the user can switch it on again.
    BlockedByUser,
    BlockedByPolicy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPage {
    Location,
    Notifications,
    Startup,
    Taskbar,
}

impl SettingsPage {
    pub fn uri(self) -> &'static str {
        match self {
            SettingsPage::Location => "ms-settings:privacy-location",
            SettingsPage::Notifications => "ms-settings:notifications",
            SettingsPage::Startup => "ms-settings:startupapps",
            SettingsPage::Taskbar => "ms-settings:taskbar",
        }
    }
}

#[cfg(windows)]
mod windows_impl;
#[cfg(windows)]
pub use windows_impl::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use other::*;
