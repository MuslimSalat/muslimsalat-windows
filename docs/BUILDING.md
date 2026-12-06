# Building and testing

## Layout

| Folder | What |
|---|---|
| `crates/core` | The rules: API answers, offline cache, schedule, alert engine, views, tray icon drawing. No operating system in it; all unit tests are here. |
| `crates/platform` | What is asked of Windows: notifications, quiet hours, location, compass, start-up, Store. Stand-ins elsewhere. |
| `src-tauri` | The app: tray, windows, audio, network, the one-second clock loop. |
| `ui` | The pages (flyout, settings, first run, countdown pill). Plain HTML, CSS and JavaScript; no npm. |
| `assets/audio` | The adhan (the website's recording with its leading silence trimmed), the Fajr adhan (`adhan-fajr.mp3`, Fajr only), a ≤ 30 s takbir clip, a chime made by `tools/make_chime.py`. |
| `packaging` | MSIX manifest, icons, build script, Store listing and privacy drafts. |
| `tools/preview` | Screenshots of the real pages in a browser, fed by the core's views of saved API answers. |

## Commands

Any system with Rust 1.86 or newer:

```bash
cargo test -p ms-core
```

```bash
python3 tools/preview/render.py
```

On Windows (Rust msvc toolchain; WebView2 is part of Windows 11):

```powershell
cargo run -p muslimsalat
```

```powershell
./packaging/build-msix.ps1 -TestSign
```

## Trying things without waiting for prayer time (debug builds only)

| Variable | Effect |
|---|---|
| `MS_CLOCK_OFFSET` | Seconds added to the clock. |
| `MS_DATA_DIR` | Keep settings and cache somewhere else. |
| `MS_MUTE` | Play silently. |
| `MS_API_BASE` | Ask another server. |

`--show flyout|settings|qibla|welcome` opens a window at start (any build). The app writes what it called,
missed and fetched to `app.log` in its data folder (`%APPDATA%\com.muslimsalat.app`).

## To check on a real Windows PC

Nothing below can be proven on another system.

1. First run: welcome window, location permission asked, Windows location used; refusal leads to search.
2. Tray icon: legible at 100 %, 150 % and 200 % scaling, on a dark and a light taskbar; tooltip; menu.
3. Flyout: sits by the tray on each taskbar position; closes on a click elsewhere; Esc; pin.
4. At a prayer time: notification with **Stop adhan**, the whole adhan plays (Fajr plays the Fajr recording, with "as-salatu khayrun min an-nawm"); Stop, Esc and closing the
   notification each stop it.
5. Sleep over a prayer time and wake more than two minutes later: a "was at" notification, no sound.
   Wake within two minutes: the adhan plays.
6. Change the clock and the time zone: nothing called twice; times refetched for the new zone.
7. Do not disturb, a Focus session, a full-screen video: silent unless "break through" is on.
8. Locked screen: the adhan still plays.
9. Start with Windows: on, off, and disabled in Task Manager.
10. Quit with "Keep notifications if I quit": the next notification arrives; with the packaged app it
    plays the short takbir, and clicking it opens the app.
11. Offline for a day; first start offline.
12. The MSIX: installs, runs, StartupTask, notifications under the package's identity, uninstall.
