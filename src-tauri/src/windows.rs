//! The windows: the flyout by the tray, Settings, first run and the countdown pill.

use crate::work::shared;
use ms_core::settings::Theme;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::Instant;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Rect, Theme as WindowTheme, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

const FLYOUT_WIDTH: f64 = 360.0;
const MARGIN: f64 = 12.0;

#[derive(Default)]
pub struct Flyout {
    /// Where the tray icon was when it was last clicked.
    anchor: Mutex<Option<(f64, f64)>>,
    hidden_at: Mutex<Option<Instant>>,
    /// Making two windows at once with one name fails.
    making: Mutex<()>,
}

fn locked<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn theme(app: &AppHandle) -> Option<WindowTheme> {
    match shared(app).lock().settings.theme {
        Theme::System => None,
        Theme::Light => Some(WindowTheme::Light),
        Theme::Dark => Some(WindowTheme::Dark),
    }
}

pub fn sync_theme(app: &AppHandle) {
    let t = theme(app);
    for w in app.webview_windows().values() {
        let _ = w.set_theme(t);
    }
}

/// Above or below the tray, wherever the taskbar is, inside the work area.
fn place(app: &AppHandle, window: &WebviewWindow) {
    let anchor = *locked(&app.state::<Flyout>().anchor);
    let monitor = anchor
        .and_then(|(x, y)| app.monitor_from_point(x, y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let (Some(monitor), Ok(size)) = (monitor, window.outer_size()) else { return };
    let area = monitor.work_area();
    let margin = (MARGIN * monitor.scale_factor()).round() as i32;
    let (left, top) = (area.position.x + margin, area.position.y + margin);
    let right = area.position.x + area.size.width as i32 - size.width as i32 - margin;
    let bottom = area.position.y + area.size.height as i32 - size.height as i32 - margin;
    let x = anchor.map_or(right, |(x, _)| (x as i32 - size.width as i32 / 2).clamp(left, right.max(left)));
    // A taskbar at the top puts the tray in the upper half of the screen.
    let upper = anchor.is_some_and(|(_, y)| y < f64::from(monitor.position().y) + f64::from(monitor.size().height) / 2.0);
    let y = if upper { top } else { bottom.max(top) };
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

fn make_flyout(app: &AppHandle, page: Option<&str>) -> tauri::Result<WebviewWindow> {
    let url = format!("flyout.html{}", page.map(|p| format!("#{p}")).unwrap_or_default());
    let window = WebviewWindowBuilder::new(app, "flyout", WebviewUrl::App(url.into()))
        .title("MuslimSalat")
        .inner_size(FLYOUT_WIDTH, 560.0)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(true)
        .visible(false)
        .theme(theme(app))
        .build()?;
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Focused(false) => {
            if !shared(&handle).flyout_pinned.load(Ordering::Relaxed) {
                hide_flyout(&handle);
            }
        }
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide_flyout(&handle);
        }
        _ => {}
    });
    Ok(window)
}

pub fn show_flyout(app: &AppHandle, page: Option<&str>) {
    let state = app.state::<Flyout>();
    let _one = locked(&state.making);
    *locked(&state.hidden_at) = None;
    let window = match app.get_webview_window("flyout") {
        Some(w) => {
            let _ = w.emit_to("flyout", "page", page.unwrap_or("today"));
            w
        }
        None => match make_flyout(app, page) {
            Ok(w) => w,
            Err(e) => return shared(app).log(&format!("flyout: {e}")),
        },
    };
    place(app, &window);
    let _ = window.show();
    let _ = window.set_focus();
}

pub fn hide_flyout(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("flyout") {
        if w.is_visible().unwrap_or(false) {
            *locked(&app.state::<Flyout>().hidden_at) = Some(Instant::now());
            let _ = w.hide();
        }
    }
}

pub fn toggle_flyout(app: &AppHandle, icon: Rect) {
    let scale = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
    let position = icon.position.to_physical::<f64>(scale);
    let size = icon.size.to_physical::<f64>(scale);
    let state = app.state::<Flyout>();
    *locked(&state.anchor) = Some((position.x + size.width / 2.0, position.y + size.height / 2.0));
    let visible = app.get_webview_window("flyout").is_some_and(|w| w.is_visible().unwrap_or(false));
    // The click on the icon has just taken the focus and hidden it: that was the closing click.
    let just_hidden = locked(&state.hidden_at).is_some_and(|t| t.elapsed().as_millis() < 350);
    if visible {
        hide_flyout(app);
    } else if !just_hidden {
        show_flyout(app, None);
    }
}

/// The page says how tall it is.
pub fn fit_flyout(app: &AppHandle, height: f64) {
    let Some(w) = app.get_webview_window("flyout") else { return };
    let limit = w
        .current_monitor()
        .ok()
        .flatten()
        .map_or(900.0, |m| f64::from(m.work_area().size.height) / m.scale_factor() - 2.0 * MARGIN);
    let _ = w.set_size(LogicalSize::new(FLYOUT_WIDTH, height.clamp(200.0, limit.max(200.0))));
    place(app, &w);
}

pub fn show_settings(app: &AppHandle, section: Option<&str>) {
    let state = app.state::<Flyout>();
    let _one = locked(&state.making);
    if let Some(w) = app.get_webview_window("settings") {
        if let Some(s) = section {
            let _ = w.emit_to("settings", "page", s);
        }
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let url = format!("settings.html{}", section.map(|s| format!("#{s}")).unwrap_or_default());
    let made = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App(url.into()))
        .title("MuslimSalat settings")
        .inner_size(860.0, 640.0)
        .min_inner_size(700.0, 480.0)
        .center()
        .theme(theme(app))
        .build();
    if let Err(e) = made {
        shared(app).log(&format!("settings window: {e}"));
    }
}

pub fn show_welcome(app: &AppHandle) {
    let state = app.state::<Flyout>();
    let _one = locked(&state.making);
    if let Some(w) = app.get_webview_window("welcome") {
        let _ = w.set_focus();
        return;
    }
    let made = WebviewWindowBuilder::new(app, "welcome", WebviewUrl::App("welcome.html".into()))
        .title("Welcome to MuslimSalat")
        .inner_size(520.0, 660.0)
        .resizable(false)
        .maximizable(false)
        .center()
        .theme(theme(app))
        .build();
    if let Err(e) = made {
        shared(app).log(&format!("welcome window: {e}"));
    }
}

pub fn close(app: &AppHandle, label: &str) {
    if label == "flyout" {
        hide_flyout(app);
    } else if let Some(w) = app.get_webview_window(label) {
        let _ = w.close();
    }
}

/// The native window handle, which the Store's dialogs need.
pub fn handle(app: &AppHandle, label: &str) -> Option<isize> {
    let window = app.get_webview_window(label)?;
    #[cfg(windows)]
    {
        window.hwnd().ok().map(|h| h.0 as isize)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

fn make_pill(app: &AppHandle) -> tauri::Result<()> {
    let saved = shared(app).lock().settings.pill_position;
    let window = WebviewWindowBuilder::new(app, "pill", WebviewUrl::App("pill.html".into()))
        .title("MuslimSalat countdown")
        .inner_size(232.0, 44.0)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .shadow(true)
        .theme(theme(app))
        .build()?;
    let on_screen = |x: i32, y: i32| app.monitor_from_point(f64::from(x) + 40.0, f64::from(y) + 20.0).ok().flatten().is_some();
    match saved {
        Some((x, y)) if on_screen(x, y) => window.set_position(PhysicalPosition::new(x, y))?,
        // Just above the clock.
        _ => {
            if let (Ok(Some(m)), Ok(size)) = (app.primary_monitor(), window.outer_size()) {
                let area = m.work_area();
                let margin = (MARGIN * m.scale_factor()) as i32;
                window.set_position(PhysicalPosition::new(
                    area.position.x + area.size.width as i32 - size.width as i32 - margin,
                    area.position.y + area.size.height as i32 - size.height as i32 - margin,
                ))?;
            }
        }
    }
    Ok(())
}

pub fn sync_pill(app: &AppHandle, wanted: bool) {
    let state = app.state::<Flyout>();
    let _one = locked(&state.making);
    match (app.get_webview_window("pill"), wanted) {
        (None, true) => {
            if let Err(e) = make_pill(app) {
                shared(app).log(&format!("countdown pill: {e}"));
            }
        }
        (Some(w), false) => {
            let _ = w.destroy();
        }
        _ => {}
    }
}

/// Once a second or so: keep the pill's place, keep it off full-screen programs, and let a flyout
/// that has been closed for a while give back its memory.
pub fn housekeeping(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("pill") {
        let full = ms_platform::fullscreen();
        let visible = w.is_visible().unwrap_or(true);
        if full && visible {
            let _ = w.hide();
        } else if !full && !visible {
            let _ = w.show();
        }
        if let Ok(p) = w.outer_position() {
            let s = shared(app);
            let mut inner = s.lock();
            if visible && inner.settings.pill_position != Some((p.x, p.y)) {
                inner.settings.pill_position = Some((p.x, p.y));
                s.save("settings.json", &inner.settings);
            }
        }
    }
    let idle = locked(&app.state::<Flyout>().hidden_at).is_some_and(|t| t.elapsed().as_secs() > 600);
    if idle {
        *locked(&app.state::<Flyout>().hidden_at) = None;
        if let Some(w) = app.get_webview_window("flyout") {
            let _ = w.destroy();
        }
    }
}
