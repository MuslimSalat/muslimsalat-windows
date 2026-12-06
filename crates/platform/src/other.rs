//! Stand-ins for development on a system that is not Windows. Notifications are printed.

use crate::{Backup, Events, LocateError, Startup, Toast};

pub fn init(_events: Events) -> Result<(), String> {
    Ok(())
}

pub fn notify(toast: &Toast) -> Result<(), String> {
    eprintln!("notification [{}] {} | {}", toast.tag, toast.title, toast.body);
    Ok(())
}

pub fn remove(_tag: &str) {}

/// Do not disturb, a Focus session, a full-screen app or a presentation.
pub fn quiet() -> bool {
    std::env::var_os("MS_QUIET").is_some()
}

pub fn locate() -> Result<(f64, f64), LocateError> {
    match std::env::var("MS_LOCATION").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some((a.parse().ok()?, b.parse().ok()?))
    }) {
        Some(p) => Ok(p),
        None => Err(LocateError::Unavailable("location is only read on Windows".into())),
    }
}

pub fn launch_at_login() -> Startup {
    Startup::Off
}

pub fn set_launch_at_login(on: bool) -> Result<Startup, String> {
    Ok(if on { Startup::On } else { Startup::Off })
}

pub fn schedule_backup(items: &[Backup]) -> Result<(), String> {
    eprintln!("{} notifications handed over for while the app is quit", items.len());
    Ok(())
}

pub fn clear_backup() {}

pub fn uses_24h() -> bool {
    false
}

pub fn taskbar_is_light() -> bool {
    std::env::var_os("MS_LIGHT_TASKBAR").is_some()
}

/// Whether Windows will show this app's notifications; `None` when that cannot be told.
pub fn notifications_on() -> Option<bool> {
    None
}

/// Degrees from true north the PC is facing, if it has a compass.
pub fn heading() -> Option<f64> {
    std::env::var("MS_HEADING").ok().and_then(|v| v.parse().ok())
}

/// Something fills the screen: a game, a video, a presentation.
pub fn fullscreen() -> bool {
    false
}

/// A plain message box, for the one case where the app cannot draw its own.
pub fn alert(title: &str, body: &str) {
    eprintln!("{title}: {body}");
}

/// Installed as a Store package.
pub fn is_packaged() -> bool {
    false
}

pub fn store_update_ready() -> Result<bool, String> {
    Ok(false)
}

pub fn install_store_update(_window: isize) -> Result<(), String> {
    Err("the Store is only on Windows".into())
}
