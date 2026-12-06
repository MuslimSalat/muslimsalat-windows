//! MuslimSalat for Windows. It lives in the notification area: no window opens unless asked for.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod commands;
mod net;
mod tray;
mod windows;
mod work;

use app::Shared;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use tauri::{AppHandle, Manager, RunEvent};

/// `--show flyout|settings|qibla|welcome` opens a window at start.
fn wanted_window(args: &[String]) -> Option<&str> {
    args.windows(2).find(|w| w[0] == "--show").map(|w| w[1].as_str())
}

fn open_at_start(app: &AppHandle, wanted: Option<&str>) {
    match wanted {
        Some("flyout") => windows::show_flyout(app, None),
        Some("qibla") => windows::show_flyout(app, Some("qibla")),
        Some("settings") => windows::show_settings(app, None),
        Some("welcome") => windows::show_welcome(app),
        _ => {}
    }
}

fn data_dir(app: &AppHandle) -> PathBuf {
    match std::env::var_os("MS_DATA_DIR") {
        Some(d) if cfg!(debug_assertions) => d.into(),
        _ => app.path().app_data_dir().unwrap_or_else(|_| std::env::temp_dir().join("MuslimSalat")),
    }
}

fn setup(app: &AppHandle) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    let _ = app.set_activation_policy(tauri::ActivationPolicy::Accessory);

    // The player answers on its own thread, and only once the state it reports to exists.
    let (ready, wait) = mpsc::channel::<AppHandle>();
    let (ended, endings) = mpsc::channel();
    let player = audio::Player::new(move |id, result| {
        let _ = ended.send((id, result));
    });
    let shared = Arc::new(Shared::load(data_dir(app), player));
    app.manage(shared.clone());
    app.manage(windows::Flyout::default());
    tray::build(app)?;
    std::thread::spawn(move || {
        let Ok(app) = wait.recv() else { return };
        for (id, result) in endings {
            work::sound_ended(&app, id, result);
        }
    });
    let _ = ready.send(app.clone());

    let events = app.clone();
    if let Err(e) = ms_platform::init(Box::new(move |event| {
        let app = events.clone();
        std::thread::spawn(move || {
            work::stop_sound(&app);
            if event == ms_platform::Event::Open {
                windows::show_flyout(&app, None);
            }
        });
    })) {
        shared.log(&format!("Windows notifications: {e}"));
    }
    // What was handed to Windows while the app was quit is the app's own job again.
    ms_platform::clear_backup();
    shared.log(&format!("started {}", ms_core::config::VERSION));

    let handle = app.clone();
    std::thread::spawn(move || {
        let (first_run, pill, login) = {
            let s = work::shared(&handle);
            let inner = s.lock();
            let st = &inner.settings;
            (!st.first_run_done, st.pill || st.tray_shows == ms_core::settings::TrayShows::NameTime, st.first_run_done && st.launch_at_login)
        };
        if login {
            work::set_startup(&work::shared(&handle), true);
        }
        windows::sync_pill(&handle, pill);
        let args: Vec<String> = std::env::args().collect();
        match wanted_window(&args) {
            Some(w) => open_at_start(&handle, Some(w)),
            None if first_run => windows::show_welcome(&handle),
            None => {}
        }
        work::start(handle.clone());
        loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            windows::housekeeping(&handle);
        }
    });
    Ok(())
}

fn main() {
    // The pages are drawn by Microsoft Edge WebView2, which a few older PCs still lack.
    if cfg!(windows) && tauri::webview_version().is_err() {
        ms_platform::alert(
            "MuslimSalat",
            "MuslimSalat needs the Microsoft Edge WebView2 Runtime. Its download page opens now; install it, then start MuslimSalat again.",
        );
        let _ = open::that_detached("https://developer.microsoft.com/microsoft-edge/webview2/");
        std::process::exit(1);
    }
    let built = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            let app = app.clone();
            std::thread::spawn(move || match wanted_window(&args) {
                Some(w) => open_at_start(&app, Some(w)),
                None => windows::show_flyout(&app, None),
            });
        }))
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::save,
            commands::search,
            commands::choose_place,
            commands::forget_place,
            commands::use_location,
            commands::methods,
            commands::preview,
            commands::stop,
            commands::pause,
            commands::dismiss,
            commands::open_link,
            commands::windows_settings,
            commands::update,
            commands::check_again,
            commands::show,
            commands::hide,
            commands::fit,
            commands::pin,
            commands::finish_welcome,
            commands::notifications_on,
            commands::heading,
            commands::page_error,
            commands::quit,
        ])
        .setup(|app| Ok(setup(app.handle())?))
        .build(tauri::generate_context!());
    let app = match built {
        Ok(a) => a,
        Err(e) => {
            eprintln!("MuslimSalat could not start: {e}");
            std::process::exit(1);
        }
    };
    app.run(|app, event| match event {
        // Closing the last window leaves the app in the tray; only Quit ends it.
        RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
        RunEvent::Exit => {
            let s = work::shared(app);
            s.player.stop();
            work::hand_over(app);
            s.log("quit");
        }
        _ => {}
    });
}
