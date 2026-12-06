//! The icon in the notification area, its tooltip and its menu.

use crate::app::{Payload, Shared};
use crate::work::{self, Pause};
use crate::windows;
use ms_core::icon;
use ms_core::settings::TrayShows;
use ms_core::tray::{Face, face};
use ms_core::view;
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

#[derive(Clone, PartialEq)]
struct Drawn {
    face: Face,
    /// Fourteenths: the width of the bar on the 16-pixel grid.
    progress: u8,
    light: bool,
    size: u32,
}

#[derive(Default)]
struct Last {
    drawn: Option<Drawn>,
    tooltip: String,
    next: String,
    playing: Option<bool>,
    paused: Option<bool>,
    pill: Option<bool>,
}

pub struct Tray {
    next: MenuItem<Wry>,
    stop: MenuItem<Wry>,
    resume: MenuItem<Wry>,
    pill: CheckMenuItem<Wry>,
    last: Mutex<Last>,
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, text: &str, enabled: bool| MenuItem::with_id(app, id, text, enabled, None::<&str>);
    let open = item("open", "Open", true)?;
    let next = item("next", "No prayer times yet", false)?;
    let stop = item("stop", "Stop adhan", false)?;
    let resume = item("resume", "Resume sounds", false)?;
    let pause = Submenu::with_items(app, "Pause sounds", true, &[&item("pause_hour", "For 1 hour", true)?, &item("pause_day", "Until tomorrow", true)?, &resume])?;
    let pill = CheckMenuItem::with_id(app, "pill", "Countdown pill", true, false, None::<&str>)?;
    let qibla = item("qibla", "Qibla", true)?;
    let settings = item("settings", "Settings\u{2026}", true)?;
    let quit = item("quit", "Quit", true)?;
    let line = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(app, &[&open, &line()?, &next, &stop, &pause, &pill, &qibla, &settings, &line()?, &quit])?;

    TrayIconBuilder::with_id("main")
        .icon(Image::new_owned(icon::render(Face::Mark, 0.0, ms_platform::taskbar_is_light(), 32), 32, 32))
        .tooltip("MuslimSalat")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let app = app.clone();
            let id = event.id().0.clone();
            // Off the main thread: making a window from inside a menu event can hang WebView2.
            std::thread::spawn(move || match id.as_str() {
                "open" => windows::show_flyout(&app, None),
                "qibla" => windows::show_flyout(&app, Some("qibla")),
                "settings" => windows::show_settings(&app, None),
                "stop" => work::stop_sound(&app),
                "pause_hour" => work::pause(&app, Pause::Hour),
                "pause_day" => work::pause(&app, Pause::Tomorrow),
                "resume" => work::pause(&app, Pause::Resume),
                "pill" => {
                    let mut new = work::shared(&app).lock().settings.clone();
                    new.pill = !new.pill;
                    work::apply(&app, new);
                }
                "quit" => app.exit(0),
                _ => {}
            });
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, rect, .. } = event {
                let app = tray.app_handle().clone();
                std::thread::spawn(move || windows::toggle_flyout(&app, rect));
            }
        })
        .build(app)?;
    app.manage(Tray { next, stop, resume, pill, last: Mutex::new(Last::default()) });
    Ok(())
}

/// Windows draws tray icons at 16 pixels times the screen's scale.
fn icon_size(app: &AppHandle) -> u32 {
    if !cfg!(windows) {
        return 32;
    }
    let scale = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
    ((16.0 * scale).round() as u32).clamp(16, 64)
}

pub fn update(app: &AppHandle, shared: &Shared, p: &Payload) {
    let (Some(tray), Some(handle)) = (app.try_state::<Tray>(), app.tray_by_id("main")) else { return };
    let now = shared.now();
    let next = p.view.next.as_ref();
    let seconds = next.map(|n| (n.at_ms - now.timestamp_millis()) / 1000);
    // Before a place is chosen there is nothing wrong: just the mark.
    let shown = match p.view.status {
        view::Status::NoPlace | view::Status::Loading => Face::Mark,
        _ => face(p.settings.tray_shows, seconds, p.view.playing.is_some(), p.view.paused),
    };
    let progress = match (next, p.settings.tray_shows) {
        (Some(n), TrayShows::Countdown) if n.at_ms > n.from_ms => {
            let done = (now.timestamp_millis() - n.from_ms) as f64 / (n.at_ms - n.from_ms) as f64;
            (done.clamp(0.0, 1.0) * 14.0).round() as u8
        }
        _ => 0,
    };
    let drawn = Drawn { face: shown, progress, light: ms_platform::taskbar_is_light(), size: icon_size(app) };
    let tooltip = view::tooltip(&p.view, now);
    let next_text = next.map_or_else(|| "No prayer times yet".to_string(), |n| format!("{} {}", n.name, n.time));
    let playing = p.view.playing.is_some() || p.preview.is_some();
    let pill = p.settings.pill;

    // Decide under the lock, call Windows after it.
    let mut last = tray.last.lock().unwrap_or_else(|e| e.into_inner());
    let icon_changed = last.drawn.as_ref() != Some(&drawn);
    let tooltip_changed = last.tooltip != tooltip;
    let next_changed = last.next != next_text;
    let playing_changed = last.playing != Some(playing);
    let paused_changed = last.paused != Some(p.view.paused);
    let pill_changed = last.pill != Some(pill);
    *last = Last { drawn: Some(drawn.clone()), tooltip: tooltip.clone(), next: next_text.clone(), playing: Some(playing), paused: Some(p.view.paused), pill: Some(pill) };
    drop(last);

    if icon_changed {
        let rgba = icon::render(drawn.face, f32::from(drawn.progress) / 14.0, drawn.light, drawn.size);
        let _ = handle.set_icon(Some(Image::new_owned(rgba, drawn.size, drawn.size)));
    }
    if tooltip_changed {
        let _ = handle.set_tooltip(Some(&tooltip));
    }
    if next_changed {
        let _ = tray.next.set_text(next_text);
    }
    if playing_changed {
        let _ = tray.stop.set_enabled(playing);
    }
    if paused_changed {
        let _ = tray.resume.set_enabled(p.view.paused);
    }
    if pill_changed {
        let _ = tray.pill.set_checked(pill);
    }
}
