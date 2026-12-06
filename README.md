# MuslimSalat for Windows

A tray app for Windows 10 and 11: adhan on time, countdown, today's times, Qibla, Ramadan mode.
It follows the shared spec in `../SPEC.md`.

**Status (6 Dec 2026): design approved; first build written. Nothing has run on Windows yet.**

Checked on a Mac: 47 core tests pass; the whole app (`cargo check -p muslimsalat --target
x86_64-pc-windows-msvc`, with a stand-in `llvm-rc` because a Mac has no Windows resource compiler) type-checks
for Windows with no errors or warnings; the debug app fetched live London times, called Fajr on time (muted), reported
missed prayers without sound after a late start, and its flyout, settings, welcome and pill pages loaded
and reached the app with no page errors logged.

Fajr adhan (6 Dec 2026): Fajr plays its own recording, `assets/audio/adhan-fajr.mp3` (a copy of
`apps/shared/audio/adhan-fajr.mp3`, 4 min 3 s); every other prayer keeps `adhan.mp3`. The choice is
`Clip::for_prayer` in `src-tauri/src/audio.rs`, with a test; suhoor, Imsak and the takbir clips are unchanged.
Provenance and permission are in `apps/shared/audio/README.md` and are kept out of the app and the Store listing.

Screens, as the app's real pages draw them in a browser from saved API answers (`python3 tools/preview/render.py`
writes them to `docs/screens/`; this is layout only, not a Windows test): [flyout](docs/screens/flyout.png),
[states](docs/screens/states.png), [updates](docs/screens/updates.png),
[Qibla and pill](docs/screens/qibla-and-pill.png), settings ([1](docs/screens/settings-1.png),
[2](docs/screens/settings-2.png)), [first run](docs/screens/first-run.png). The flyout and settings
sheets match the approved boards; the states, updates, first-run and Qibla sheets were looked at too and
the preview reports no broken images (an earlier broken-image box on the Qibla dial was a screenshot timing
artefact).

Not done: the app has never been linked or run on Windows (no Windows PC or VM yet); the MSIX script has never
run; English only (no language setting yet).

- Building and testing, including what to check on a real PC: [docs/BUILDING.md](docs/BUILDING.md)

- Design notes: [docs/DESIGN.md](docs/DESIGN.md)
- Mockup source: `design/gen_mockups.py` writes the canvas files; `design/render_boards.py` renders them to PNG.

## Approved design

### 6 December 2026

- **Artifact:** https://claude.ai/artifact/2aytXK7J3S4YM12vvP4LsH (version `1796520994-c776`)
- **The user's answer:** "Approve, Tauri 2". No changes asked.

#### Features as approved

- Tray icon: countdown, or icon only; tooltip; optional countdown pill; right-click menu
- Flyout: today's times, countdown, Hijri date, per-prayer alert button, pause sounds, Qibla
- Adhan (bundled; about 3 min 20 s once the 9 s of silence it starts with are skipped), chime, silent
  notification or off, per prayer; volume; Stop everywhere
- Ramadan mode by itself: banner, day count, Suhoor reminder, Imsak, Iftar = Maghrib (once)
- Sleep, restart, clock and time-zone safe: never an adhan more than 2 minutes late
- Respects Do not disturb and Focus; optional break-through, off by default
- Works offline from a month-ahead cache; times shown in the chosen place's zone
- Location from Windows (with permission) or city search; saved places
- First run in three steps; settings window; light, dark or system; 12/24 h; start with Windows
- Backup notifications if the app is quit (to be proven on Windows)
- Your local mosque's timetable by default, named on the flyout and in settings; method or Asr replace it
  only if you pick one
- A new method or timetable on the server reaches the app silently; new app versions are offered from the
  Microsoft Store
- Donate button in Settings › About only: opens the donate page in the browser; no payment in the app
- English first; other languages reuse the website's strings where they fit

#### Decisions

| Question | Answer |
|---|---|
| Design | Approved |
| Stack | Tauri 2 (answered) |
| Tray default | Countdown number. Approved as shown; not answered separately |
| Imsak equal to Fajr | One row, one alert (the Fajr one). Approved as shown (boards 2 and 3); not answered separately, and the shared spec is unchanged |
| Settings added beyond the spec: "Countdown pill", "Keep notifications if I quit" | Approved as shown; not answered separately |
| GitHub Actions | Not to be used (the user, before approval) |
| Which Windows PC or VM to test on | **Open** |
| Identifier (`com.muslimsalat.app` proposed), Partner Center account, app name | **Open** |
| Fajr adhan recording | **Open**; the single recording plays for Fajr until one is supplied |

#### Boards

Rendered with headless Chrome on this Mac and checked by eye on 6 December 2026 (fonts fall back to Inter,
since Segoe UI is not on macOS). Two drawing faults were seen and are kept in these images, which show what
was approved; the app must not repeat them:

- Board 5, Display: the "Countdown" and "Icon only" tray previews are drawn white on a light ground, so they
  do not show.
- Board 1: the "Pin it once" box runs 16 px past the right margin.

![1 Tray](docs/design/01-main.png)
![2 Flyout](docs/design/02-flyout.png)
![3 Notifications](docs/design/03-toasts.png)
![4 First run](docs/design/04-firstrun.png)
![5 Settings](docs/design/05-settings.png)
![6 Qibla and search](docs/design/06-qiblasearch.png)
![7 Offline and errors](docs/design/07-states.png)
![8 Features and stack, as asked before approval](docs/design/08-plan.png)
![9 Updates and notices](docs/design/09-updates.png)
