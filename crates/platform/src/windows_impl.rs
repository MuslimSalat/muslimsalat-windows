//! Windows itself. Works both installed from the Store (a package, with an identity of its own)
//! and run as a plain program, where the app registers a notification identity for the user.

use crate::{Backup, Event, Events, LocateError, Startup, Toast};
use std::collections::VecDeque;
use std::sync::{Mutex, OnceLock};
use windows::ApplicationModel::{StartupTask, StartupTaskState};
use windows::Data::Xml::Dom::XmlDocument;
use windows::Devices::Geolocation::{GeolocationAccessStatus, Geolocator, PositionAccuracy};
use windows::Devices::Sensors::Compass;
use windows::Foundation::{DateTime, TypedEventHandler};
use windows::Services::Store::{StoreContext, StorePackageUpdate};
use windows::UI::Notifications::{
    NotificationSetting, ScheduledToastNotification, ToastActivatedEventArgs, ToastDismissalReason, ToastDismissedEventArgs,
    ToastNotification, ToastNotificationManager, ToastNotificationMode, ToastNotifier,
};
use windows::UI::Shell::FocusSessionManager;
use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
use windows::Win32::Globalization::GetLocaleInfoEx;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_DWORD, RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::UI::Shell::{
    IInitializeWithWindow, QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    SetCurrentProcessExplicitAppUserModelID,
};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONWARNING, MB_OK, MessageBoxW};
use windows::core::{AgileReference, HSTRING, IInspectable, Interface, PCWSTR, w};
use windows_collections::IVectorView;

/// The notification identity of the app when it is not a Store package.
const AUMID: &str = "MuslimSalat.Windows";
/// The task id in the package manifest (packaging/AppxManifest.xml).
const STARTUP_TASK: &str = "MuslimSalatStartup";
const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APPROVED_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: PCWSTR = w!("MuslimSalat");
const ICON: &[u8] = include_bytes!("../../../src-tauri/icons/128x128.png");

static EVENTS: OnceLock<Events> = OnceLock::new();
/// A notification answers clicks only while its object lives.
static SHOWN: Mutex<VecDeque<ToastNotification>> = Mutex::new(VecDeque::new());
static UPDATES: Mutex<Option<AgileReference<IVectorView<StorePackageUpdate>>>> = Mutex::new(None);

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// A plain message box, for the one case where the app cannot draw its own.
pub fn alert(title: &str, body: &str) {
    let (title, body) = (HSTRING::from(title), HSTRING::from(body));
    // SAFETY: both strings are terminated and outlive the call; there is no owner window.
    unsafe { MessageBoxW(None, &body, &title, MB_OK | MB_ICONWARNING) };
}

pub fn is_packaged() -> bool {
    const APPMODEL_ERROR_NO_PACKAGE: u32 = 15700;
    let mut length = 0u32;
    // SAFETY: asking only for the length writes nothing else.
    let result = unsafe { GetCurrentPackageFullName(&mut length, None) };
    result.0 != APPMODEL_ERROR_NO_PACKAGE
}

fn set_string(key: &str, name: PCWSTR, value: &str) -> Result<(), String> {
    let (key, value) = (wide(key), wide(value));
    // SAFETY: both strings are terminated and outlive the call; the size is in bytes.
    let result = unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, PCWSTR(key.as_ptr()), name, REG_SZ.0, Some(value.as_ptr().cast()), (value.len() * 2) as u32)
    };
    if result == ERROR_SUCCESS { Ok(()) } else { Err(format!("registry error {}", result.0)) }
}

fn read_dword(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = 4u32;
    // SAFETY: `value` has room for the four bytes asked for.
    let result = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, name, RRF_RT_REG_DWORD, None, Some((&raw mut value).cast()), Some(&mut size)) };
    (result == ERROR_SUCCESS).then_some(value)
}

fn register_identity() -> Result<(), String> {
    let folder = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from).ok_or("no LOCALAPPDATA")?.join("MuslimSalat");
    std::fs::create_dir_all(&folder).map_err(text)?;
    let icon = folder.join("notification.png");
    std::fs::write(&icon, ICON).map_err(text)?;
    let key = format!("Software\\Classes\\AppUserModelId\\{AUMID}");
    set_string(&key, w!("DisplayName"), "MuslimSalat")?;
    set_string(&key, w!("IconUri"), &icon.to_string_lossy())?;
    let id = HSTRING::from(AUMID);
    // SAFETY: a terminated string that outlives the call.
    unsafe { SetCurrentProcessExplicitAppUserModelID(&id) }.map_err(text)
}

pub fn init(events: Events) -> Result<(), String> {
    let _ = EVENTS.set(events);
    if is_packaged() { Ok(()) } else { register_identity() }
}

fn notifier() -> windows::core::Result<ToastNotifier> {
    if is_packaged() {
        ToastNotificationManager::CreateToastNotifier()
    } else {
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn document(xml: &str) -> windows::core::Result<XmlDocument> {
    let doc = XmlDocument::new()?;
    doc.LoadXml(&HSTRING::from(xml))?;
    Ok(doc)
}

fn visual(title: &str, body: &str) -> String {
    format!("<visual><binding template=\"ToastGeneric\"><text>{}</text><text>{}</text></binding></visual>", escape(title), escape(body))
}

fn toast_xml(toast: &Toast, urgent: bool) -> String {
    // "reminder" keeps the notification, with its Stop button, on screen while the adhan plays.
    let scenario = if urgent { " scenario=\"urgent\"" } else if toast.stop { " scenario=\"reminder\"" } else { "" };
    let audio = if toast.sound { "<audio src=\"ms-winsoundevent:Notification.Default\"/>" } else { "<audio silent=\"true\"/>" };
    let actions = if toast.stop {
        "<actions><action content=\"Stop adhan\" arguments=\"stop\"/><action content=\"Open\" arguments=\"open\"/></actions>"
    } else {
        ""
    };
    format!("<toast launch=\"open\"{scenario}>{}{audio}{actions}</toast>", visual(&toast.title, &toast.body))
}

fn send(event: Event) {
    if let Some(events) = EVENTS.get() {
        events(event);
    }
}

fn show(toast: &Toast, urgent: bool) -> windows::core::Result<()> {
    let note = ToastNotification::CreateToastNotification(&document(&toast_xml(toast, urgent))?)?;
    note.SetTag(&HSTRING::from(toast.tag.as_str()))?;
    note.SetGroup(&HSTRING::from("alerts"))?;
    note.Activated(&TypedEventHandler::<ToastNotification, IInspectable>::new(|_, args| {
        let argument = args.as_ref().and_then(|a| a.cast::<ToastActivatedEventArgs>().ok()).and_then(|a| a.Arguments().ok());
        send(if argument.is_some_and(|a| a == "stop") { Event::Stop } else { Event::Open });
        Ok(())
    }))?;
    if toast.stop {
        note.Dismissed(&TypedEventHandler::<ToastNotification, ToastDismissedEventArgs>::new(|_, args| {
            // Closed by the user, not merely tidied away.
            if args.as_ref().and_then(|a| a.Reason().ok()) == Some(ToastDismissalReason::UserCanceled) {
                send(Event::Stop);
            }
            Ok(())
        }))?;
    }
    notifier()?.Show(&note)?;
    let mut shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    shown.push_back(note);
    while shown.len() > 16 {
        shown.pop_front();
    }
    Ok(())
}

pub fn notify(toast: &Toast) -> Result<(), String> {
    match show(toast, toast.urgent) {
        // Windows 10 does not know "urgent".
        Err(_) if toast.urgent => show(toast, false).map_err(text),
        other => other.map_err(text),
    }
}

pub fn remove(tag: &str) {
    let Ok(history) = ToastNotificationManager::History() else { return };
    let (tag, group) = (HSTRING::from(tag), HSTRING::from("alerts"));
    let _ = if is_packaged() { history.RemoveGroupedTag(&tag, &group) } else { history.RemoveGroupedTagWithId(&tag, &group, &HSTRING::from(AUMID)) };
}

pub fn notifications_on() -> Option<bool> {
    notifier().ok()?.Setting().ok().map(|s| s == NotificationSetting::Enabled)
}

pub fn fullscreen() -> bool {
    // SAFETY: no pointers of ours are involved.
    let state = unsafe { SHQueryUserNotificationState() };
    state.is_ok_and(|s| s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE)
}

/// Do not disturb, a Focus session, a full-screen app or a presentation. A locked screen is not
/// quiet: that is when the adhan matters.
pub fn quiet() -> bool {
    // Each of these exists only on newer versions of Windows; one that is missing says nothing.
    let do_not_disturb = ToastNotificationManager::GetDefault()
        .and_then(|m| m.NotificationMode())
        .is_ok_and(|mode| mode != ToastNotificationMode::Unrestricted);
    let focus = FocusSessionManager::IsSupported().unwrap_or(false)
        && FocusSessionManager::GetDefault().and_then(|m| m.IsFocusActive()).unwrap_or(false);
    do_not_disturb || focus || fullscreen()
}

pub fn locate() -> Result<(f64, f64), LocateError> {
    let failed = |e: windows::core::Error| LocateError::Unavailable(e.to_string());
    let access = Geolocator::RequestAccessAsync().and_then(|a| a.get()).map_err(failed)?;
    if access == GeolocationAccessStatus::Denied {
        return Err(LocateError::Denied);
    }
    let locator = Geolocator::new().map_err(failed)?;
    locator.SetDesiredAccuracy(PositionAccuracy::Default).map_err(failed)?;
    let position = locator.GetGeopositionAsync().and_then(|a| a.get()).map_err(|e| {
        // E_ACCESSDENIED: location was switched off between asking and reading.
        if e.code().0 as u32 == 0x8007_0005 { LocateError::Denied } else { failed(e) }
    })?;
    let point = position.Coordinate().and_then(|c| c.Point()).and_then(|p| p.Position()).map_err(failed)?;
    Ok((point.Latitude, point.Longitude))
}

pub fn heading() -> Option<f64> {
    let reading = Compass::GetDefault().ok()?.GetCurrentReading().ok()?;
    reading.HeadingTrueNorth().and_then(|h| h.Value()).ok().or_else(|| reading.HeadingMagneticNorth().ok())
}

fn startup_state(state: StartupTaskState) -> Startup {
    match state {
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => Startup::On,
        StartupTaskState::DisabledByUser => Startup::BlockedByUser,
        StartupTaskState::DisabledByPolicy => Startup::BlockedByPolicy,
        _ => Startup::Off,
    }
}

fn startup_task() -> windows::core::Result<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(STARTUP_TASK))?.get()
}

/// Task Manager records its "disabled" in a key of its own; an odd first byte means off.
fn disabled_in_task_manager() -> bool {
    let mut value = [0u8; 12];
    let mut size = value.len() as u32;
    // SAFETY: `size` says how much room `value` has.
    let result = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, APPROVED_KEY, NAME, RRF_RT_REG_BINARY, None, Some(value.as_mut_ptr().cast()), Some(&mut size))
    };
    result == ERROR_SUCCESS && value[0] % 2 == 1
}

fn in_run_key() -> bool {
    let mut size = 0u32;
    // SAFETY: only the size is asked for.
    let result = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, NAME, windows::Win32::System::Registry::RRF_RT_REG_SZ, None, None, Some(&mut size))
    };
    result == ERROR_SUCCESS
}

pub fn launch_at_login() -> Startup {
    if is_packaged() {
        return startup_task().and_then(|t| t.State()).map_or(Startup::Off, startup_state);
    }
    match (in_run_key(), disabled_in_task_manager()) {
        (true, true) => Startup::BlockedByUser,
        (true, false) => Startup::On,
        _ => Startup::Off,
    }
}

pub fn set_launch_at_login(on: bool) -> Result<Startup, String> {
    if is_packaged() {
        let task = startup_task().map_err(text)?;
        if !on {
            task.Disable().map_err(text)?;
            return task.State().map(startup_state).map_err(text);
        }
        return task.RequestEnableAsync().and_then(|a| a.get()).map(startup_state).map_err(text);
    }
    if on {
        let exe = std::env::current_exe().map_err(text)?;
        set_string("Software\\Microsoft\\Windows\\CurrentVersion\\Run", NAME, &format!("\"{}\"", exe.display()))?;
    } else {
        // SAFETY: constant, terminated strings. A value that is not there is already off.
        let _ = unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, NAME) };
    }
    Ok(launch_at_login())
}

pub fn schedule_backup(items: &[Backup]) -> Result<(), String> {
    clear_backup();
    let notifier = notifier().map_err(text)?;
    let packaged = is_packaged();
    for item in items.iter().take(200) {
        // The short takbir clip can only be named from inside a package.
        let sound = if item.takbir && packaged { "ms-appx:///Assets/takbir.mp3" } else { "ms-winsoundevent:Notification.Default" };
        let launch = if packaged { " launch=\"muslimsalat:open\" activationType=\"protocol\"" } else { "" };
        let xml = format!("<toast duration=\"long\"{launch}>{}<audio src=\"{sound}\"/></toast>", visual(&item.title, &item.body));
        // Windows counts 100 ns steps from 1601.
        let at = DateTime { UniversalTime: (item.at_unix_ms + 11_644_473_600_000) * 10_000 };
        let note = document(&xml).and_then(|d| ScheduledToastNotification::CreateScheduledToastNotification(&d, at)).map_err(text)?;
        note.SetTag(&HSTRING::from(item.tag.as_str())).map_err(text)?;
        note.SetGroup(&HSTRING::from("backup")).map_err(text)?;
        notifier.AddToSchedule(&note).map_err(text)?;
    }
    Ok(())
}

pub fn clear_backup() {
    let Ok(notifier) = notifier() else { return };
    let Ok(scheduled) = notifier.GetScheduledToastNotifications() else { return };
    for note in scheduled {
        let _ = notifier.RemoveFromSchedule(&note);
    }
}

pub fn uses_24h() -> bool {
    const LOCALE_SSHORTTIME: u32 = 0x79;
    let mut buffer = [0u16; 80];
    // SAFETY: a null name is the user's own locale; the buffer's length goes with it.
    let length = unsafe { GetLocaleInfoEx(PCWSTR::null(), LOCALE_SSHORTTIME, Some(&mut buffer)) };
    length > 0 && String::from_utf16_lossy(&buffer[..length as usize - 1]).contains('H')
}

pub fn taskbar_is_light() -> bool {
    read_dword(w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("SystemUsesLightTheme")) == Some(1)
}

/// Asks the Store, and keeps its answer for installing.
pub fn store_update_ready() -> Result<bool, String> {
    let found = StoreContext::GetDefault().and_then(|c| c.GetAppAndOptionalStorePackageUpdatesAsync()).and_then(|a| a.get()).map_err(text)?;
    let ready = found.Size().map_err(text)? > 0;
    // An agile reference may be taken to another thread, where installing happens.
    let kept = if ready { Some(AgileReference::new(&found).map_err(text)?) } else { None };
    *UPDATES.lock().unwrap_or_else(|e| e.into_inner()) = kept;
    Ok(ready)
}

/// Starts the Store's own download-and-install, which asks the user first. Must be called on the
/// thread that owns `window`.
pub fn install_store_update(window: isize) -> Result<(), String> {
    let updates = UPDATES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().ok_or("the Store reported no update")?.resolve().map_err(text)?;
    let context = StoreContext::GetDefault().map_err(text)?;
    let owner: IInitializeWithWindow = context.cast().map_err(text)?;
    // SAFETY: `window` is the handle of one of the app's own open windows.
    unsafe { owner.Initialize(HWND(window as *mut _)) }.map_err(text)?;
    context.RequestDownloadAndInstallStorePackageUpdatesAsync(&updates).map_err(text)?;
    Ok(())
}
