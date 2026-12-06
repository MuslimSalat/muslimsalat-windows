//! What the pages may ask for.

use crate::app::Payload;
use crate::audio::Clip;
use crate::net::Failure;
use crate::work::{self, Pause, shared};
use crate::windows;
use ms_core::api::{Method, Query};
use ms_core::config;
use ms_core::geo;
use ms_core::settings::{Place, Settings};
use ms_platform::{LocateError, SettingsPage};
use serde::Serialize;
use std::sync::atomic::Ordering;
use tauri::AppHandle;

#[derive(Serialize)]
pub struct Found {
    query: String,
    label: String,
    method: String,
}

#[tauri::command(async)]
pub fn snapshot(window: tauri::WebviewWindow, app: AppHandle) -> Payload {
    if cfg!(debug_assertions) {
        shared(&app).log(&format!("{} page asked for the state", window.label()));
    }
    shared(&app).payload()
}

#[tauri::command(async)]
pub fn save(app: AppHandle, settings: Settings) -> Payload {
    work::apply(&app, settings);
    shared(&app).payload()
}

fn plain(f: Failure) -> String {
    match f {
        Failure::NotFound(_) => "notfound".into(),
        Failure::Offline(_) => "offline".into(),
        Failure::Server(_) => "server".into(),
    }
}

fn look_up(app: &AppHandle, text: String) -> Result<Found, String> {
    let s = shared(app);
    let (method, asr) = {
        let inner = s.lock();
        (inner.settings.method.clone(), inner.settings.asr)
    };
    let query = Query { place: text.clone(), method, asr };
    let answer = s.client.search(&query).map_err(plain)?;
    Ok(Found { query: text, label: answer.place.label(), method: answer.place.method_name })
}

#[tauri::command(async)]
pub fn search(app: AppHandle, text: String) -> Result<Found, String> {
    let text = text.trim().to_string();
    if text.is_empty() || text.len() > 120 {
        return Err("notfound".into());
    }
    look_up(&app, text)
}

#[tauri::command(async)]
pub fn choose_place(app: AppHandle, query: String, label: String) -> Payload {
    let mut new = shared(&app).lock().settings.clone();
    let place = Place { query, label };
    new.auto_location = false;
    new.save_place(place.clone());
    new.place = Some(place);
    work::apply(&app, new);
    shared(&app).payload()
}

#[tauri::command(async)]
pub fn forget_place(app: AppHandle, label: String) -> Payload {
    let mut new = shared(&app).lock().settings.clone();
    new.saved_places.retain(|p| p.label != label);
    work::apply(&app, new);
    shared(&app).payload()
}

/// "Use my location": Windows asks the user the first time.
#[tauri::command(async)]
pub fn use_location(app: AppHandle) -> Result<Payload, String> {
    let (lat, lng) = ms_platform::locate().map_err(|e| match e {
        LocateError::Denied => "denied".to_string(),
        LocateError::Unavailable(_) => "unavailable".to_string(),
    })?;
    let query = geo::query(lat, lng);
    let label = look_up(&app, query.clone()).map(|f| f.label).unwrap_or_else(|_| "Current location".into());
    let mut new = shared(&app).lock().settings.clone();
    new.auto_location = true;
    new.place = Some(Place { query, label });
    work::apply(&app, new);
    Ok(shared(&app).payload())
}

#[tauri::command(async)]
pub fn methods(app: AppHandle) -> Result<Vec<Method>, String> {
    let s = shared(&app);
    let saved = s.lock().methods.clone();
    if !saved.is_empty() {
        return Ok(saved);
    }
    let list = s.client.methods().map_err(plain)?;
    s.lock().methods = list.clone();
    s.save("methods.json", &list);
    Ok(list)
}

#[tauri::command(async)]
pub fn preview(app: AppHandle, kind: String) {
    work::preview(&app, if kind == "chime" { Clip::Chime } else { Clip::Adhan });
}

#[tauri::command(async)]
pub fn stop(app: AppHandle) {
    work::stop_sound(&app);
}

#[tauri::command(async)]
pub fn pause(app: AppHandle, kind: String) {
    work::pause(&app, match kind.as_str() {
        "hour" => Pause::Hour,
        "tomorrow" => Pause::Tomorrow,
        _ => Pause::Resume,
    });
}

#[tauri::command(async)]
pub fn dismiss(app: AppHandle, kind: String, id: String) {
    let s = shared(&app);
    {
        let mut inner = s.lock();
        match kind.as_str() {
            "notice" => inner.memory.seen_notice = Some(id),
            "update" => inner.memory.dismissed_version = Some(id),
            _ => return,
        }
        s.save("updates.json", &inner.memory);
    }
    work::publish(&app);
}

fn open_address(url: &str) -> Result<(), String> {
    let allowed = ["https://", "ms-settings:", "ms-windows-store:"];
    if !allowed.iter().any(|p| url.starts_with(p)) {
        return Err("not an address the app opens".into());
    }
    open::that_detached(url).map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn open_link(url: String) -> Result<(), String> {
    open_address(&url)
}

#[tauri::command(async)]
pub fn windows_settings(page: String) -> Result<(), String> {
    let page = match page.as_str() {
        "location" => SettingsPage::Location,
        "startup" => SettingsPage::Startup,
        "taskbar" => SettingsPage::Taskbar,
        _ => SettingsPage::Notifications,
    };
    open_address(page.uri())
}

/// The banner's button: the Store installs, never in or just before an adhan.
#[tauri::command(async)]
pub fn update(app: AppHandle, url: String) -> Result<(), String> {
    let s = shared(&app);
    if !ms_platform::is_packaged() {
        return open_address(if url.is_empty() { config::SITE_URL } else { &url });
    }
    let soon = {
        let inner = s.lock();
        let now = s.now();
        inner.adhan.is_some() || s.view(&inner, now).next.is_some_and(|n| n.at_ms - now.timestamp_millis() < 10 * 60 * 1000)
    };
    if soon {
        return Err("soon".into());
    }
    let handle = app.clone();
    app.run_on_main_thread(move || {
        let window = windows::handle(&handle, "flyout").or_else(|| windows::handle(&handle, "settings")).unwrap_or(0);
        if let Err(e) = ms_platform::install_store_update(window) {
            shared(&handle).log(&format!("Store update: {e}"));
            let _ = open_address("ms-windows-store://downloadsandupdates");
        }
    })
    .map_err(|e| e.to_string())
}

#[tauri::command(async)]
pub fn check_again(app: AppHandle) {
    let s = shared(&app);
    {
        let mut inner = s.lock();
        inner.retry_at = None;
        inner.next_check = s.now();
        inner.memory.checked_at = None;
    }
    work::publish(&app);
}

#[tauri::command(async)]
pub fn show(app: AppHandle, window: String, section: Option<String>) {
    match window.as_str() {
        "settings" => {
            windows::hide_flyout(&app);
            windows::show_settings(&app, section.as_deref());
        }
        "welcome" => windows::show_welcome(&app),
        _ => windows::show_flyout(&app, section.as_deref()),
    }
}

#[tauri::command(async)]
pub fn hide(app: AppHandle, window: String) {
    windows::close(&app, &window);
}

#[tauri::command(async)]
pub fn fit(app: AppHandle, height: f64) {
    // Shows in a debug run that the page drew and can reach the app.
    if cfg!(debug_assertions) {
        shared(&app).log(&format!("flyout drawn, {height} high"));
    }
    windows::fit_flyout(&app, height);
}

#[tauri::command(async)]
pub fn pin(app: AppHandle, on: bool) {
    shared(&app).flyout_pinned.store(on, Ordering::Relaxed);
    work::publish(&app);
}

#[tauri::command(async)]
pub fn finish_welcome(app: AppHandle) {
    let mut new = shared(&app).lock().settings.clone();
    new.first_run_done = true;
    let on = new.launch_at_login;
    work::apply(&app, new);
    work::set_startup(&shared(&app), on);
    windows::close(&app, "welcome");
    windows::show_flyout(&app, None);
}

#[tauri::command(async)]
pub fn notifications_on() -> Option<bool> {
    ms_platform::notifications_on()
}

#[tauri::command(async)]
pub fn heading() -> Option<f64> {
    ms_platform::heading()
}

/// Something went wrong inside a page.
#[tauri::command(async)]
pub fn page_error(app: AppHandle, text: String) {
    shared(&app).log(&format!("page: {}", text.chars().filter(|c| !c.is_control()).take(500).collect::<String>()));
}

#[tauri::command(async)]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
