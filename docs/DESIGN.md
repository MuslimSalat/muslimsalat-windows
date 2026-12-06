# Windows app: design, stack and open questions

Mockups: https://claude.ai/artifact/2aytXK7J3S4YM12vvP4LsH (proposed, not yet approved).

## Surfaces

| Surface | Design |
|---|---|
| Tray icon | Redrawn each minute: minutes under 1 h, whole hours above ("1h"), gold badge in the last 15 min, stop square while the adhan plays, plain mark for "icon only" and paused sounds, orange mark when there are no cached times. Follows the taskbar theme. |
| Tooltip | "Asr in 1 h 12 min · 1:37 PM / London · Hijri date" |
| Countdown pill | Optional, off by default. Small always-on-top window above the clock: name, time, countdown. Draggable; hidden in full screen. It carries the spec's "next prayer name + time" choice. |
| Right-click menu | Open, next prayer, stop adhan, pause sounds, pill, Qibla, settings, quit |
| Flyout | 360 px: place, hero countdown, today's rows with per-prayer alert button, Ramadan banner and rows, quick toggles. Adhan-playing state with Stop. |
| Notifications | Adhan (Stop, Open), Suhoor, Imsak, reminder, missed after sleep, quiet under Do not disturb |
| First run | Welcome, Location, Alerts, then a summary with "pin the tray icon" help |
| Settings | Own window; the seven SPEC §4 sections |
| Other | Qibla (dial, bearing, distance), city search, offline, no cache, loading, server error |
| Updates | Flyout rows for update available, please update, notice and installing; version row with "Check now" in General |

## Windows limits that shaped it

- A tray icon is a 16 px picture (20–32 px on high-DPI); it cannot show text.
- New tray icons start behind the ^ overflow; an app cannot pin itself.
- Windows 11 has no taskbar toolbar API, so the pill is a floating window, not part of the taskbar.
- A sleeping PC cannot call the adhan. More than 2 minutes late after resume: notify only.
- No vibration on PCs, so "Vibrate only" is hidden.
- Do not disturb: `ToastNotificationManagerForUser.NotificationMode` and `FocusSessionManager` are the
  documented reads (introduced in build 23504). Behaviour on Windows 10 and older Windows 11 is untested.
  `SHQueryUserNotificationState` covers full screen and presentation, not Do not disturb.

## Stack (proposed: Tauri 2, not yet confirmed)

| | Tauri 2 (Rust core, web UI) | WinUI 3 / .NET |
|---|---|---|
| Build from this Mac | Core and UI build and test; Windows build needs Windows | WinUI cannot be built; .NET not installed |
| UI screenshots on this Mac | Yes, in a browser | No |
| Windows APIs | Microsoft's `windows` crate | Native |
| MSIX | Not a Tauri output: add a manifest and pack on Windows; the Store signs it | Standard output |
| Linux later | Yes | No |

Plan if confirmed: a pure Rust core crate (parsing, time zones, schedule, resume catch-up, Ramadan,
de-duplication) with unit tests; a thin Windows layer (toasts, location, notification mode, power and clock
events, startup task); web views destroyed when hidden; adhan played from Rust.

## Local mosque matching (SPEC §2, the top requirement)

- Send no `method` and no `asr` unless the user picked one in settings. Never store the server's
  `prayer_method_id` and send it back.
- Both settings default to "Automatic: my local mosque". The flyout, first-run summary and settings show
  "Times: <prayer_method_name>".
- Automatic location: send `lat,lng` rounded to 4 decimals; fetch again after a move of more than about
  5 km (a new city comes with that fetch). Check on launch, resume, network change and periodically.
- Checked 6 Dec 2026 with the Windows key: Manchester by name and by `lat,lng` both answer Manchester
  Central Mosque. That mosque's own Asr is the Hanafi one (2:04 PM); `asr=shafi` changes it to 1:36 PM.

## Support MuslimSalat (SPEC §8)

A "Donate" button in Settings › General › About only, never on the flyout or in notifications. It opens the
donate page named in SPEC §8 in the default browser; the URL is not shown. No amounts or payment form in
the app. Behind one `SUPPORT_ENABLED` flag.

## When the design is approved (SPEC §6)

Write "## Approved design" in `README.md`: date, artifact link, feature list as approved, every decision with
the user's answer, and one rendered and checked PNG per board in `docs/design/`. A later re-approval gets
its own dated entry; earlier ones stay.

## Updates (SPEC §7)

- Check `/api/apps.json` (no key, `If-None-Match`) at launch, after resume and daily; failure does nothing.
  Not deployed yet (6 Dec 2026): develop against a local v5 or a fixture.
- `data_version` changed: refetch times and methods, swap them in when they arrive, reschedule. The old cache
  stays until then, so a failed refetch never leaves the app without alerts.
- `latest` newer: dismissible flyout row, once per version. Below `minimum`: persistent "Please update";
  times and alerts keep working. `notice`: once per id.
- One banner at a time: please update, offline or error, notice, update. None while the adhan plays.
- Store build: `Windows.Services.Store.StoreContext` checks and installs (needs the window handle in a
  desktop app); fall back to the Store page. No Tauri updater. Never start an install during an adhan or
  just before a prayer. Relaunch after install is to be proven on Windows.

## Testing

| Where | What it can prove |
|---|---|
| This Mac (M1, 16 GB, 15 GB free on 6 Dec 2026) | Core unit tests, UI screenshots; cross-building the Windows program should be possible (not yet tried). No room for a Windows VM. |
| Real Windows PC or VM (required) | Tray at several scales, toasts and Stop, audio, sleep/resume, Do not disturb, location, MSIX packaging, install and Store update |

GitHub Actions is ruled out (user, 6 Dec 2026). Nothing is pushed anywhere.

## Findings about the shared data

- `imsak` equals `fajr` except where `ImsakMinutes` (v5 `internal/core/compute.go`) gives 10 minutes.
  Proposed: when equal, one row and one alert (the Fajr one). Needs the user's decision for all platforms.
- `adhan.mp3` is 213.4 s with sound from 9.0 s to 210.2 s: trim the silence for playback.
- `date_for` is unpadded ("2026-12-6"); times look like "6:05 am"; `state` can equal `city`.
- Search returns one best match, not a list; there is no suggestion endpoint.
- The Windows API key is live (6 Dec 2026). Unknown keys also get HTTP 200, so only the admin usage page proves a key.

## Open questions for the user

1. Which Windows PC or VM is available (Windows 11? Windows 10?)
2. Design approval, and Tauri 2
3. Tray default: countdown number (proposed) or icon only
4. Imsak equal to Fajr: one alert?
5. `com.muslimsalat.app`, Partner Center account and reserved app name
6. A Fajr adhan recording
7. Two additions to the spec's settings: "Countdown pill" (Display) and "Keep notifications if I quit" (General)
