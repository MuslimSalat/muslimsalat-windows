# MuslimSalat for Windows

Prayer times and the adhan from the notification area. A tray app for Windows 10 and 11 with a countdown, today's times, Qibla and Ramadan mode, that works offline and uses your local mosque's timetable by default.

Part of [MuslimSalat](https://muslimsalat.com). Built with Rust and Tauri 2, with a plain HTML, CSS and JavaScript UI.

| | |
|:-:|:-:|
| <img src="docs/screens/flyout.png" width="420" alt="Flyout: today, Ramadan, adhan playing"> | <img src="docs/screens/settings-1.png" width="420" alt="Settings"> |
| <img src="docs/screens/qibla-and-pill.png" width="420" alt="Qibla and countdown pill"> | <img src="docs/screens/first-run.png" width="420" alt="First run"> |

These are the app's real pages, drawn in a browser from saved API answers by `tools/preview/render.py`.

<details>
<summary>More screens</summary>

| | |
|:-:|:-:|
| More settings<br><img src="docs/screens/settings-2.png" width="420"> | Offline and errors<br><img src="docs/screens/states.png" width="420"> |
| Updates and notices<br><img src="docs/screens/updates.png" width="420"> | |

</details>

## Features

- **Tray icon** with a countdown (or icon only), a tooltip, a right-click menu and an optional always-on-top countdown pill
- **Flyout** with the next prayer, today's times, the Hijri date, a per-prayer alert button, pause sounds and Qibla
- **Alerts** for each prayer: adhan, chime, silent notification or off, plus an optional reminder and a Stop button everywhere
- **Ramadan mode** that switches on by itself: banner, day count, Suhoor reminder, Imsak and Iftar
- **Safe across sleep, restarts, clock and time-zone changes**: an adhan is never more than 2 minutes late
- **Respects Do not disturb and Focus**, with an optional break-through setting (off by default)
- **Local mosque times** by default, or any calculation method you choose
- **Works offline** from a month-ahead cache, with no account, ads or tracking. English only for now

## Getting started

### Requirements

- Rust 1.86 or newer
- To run the app: Windows 10 (build 19041) or 11, the Rust `msvc` toolchain and WebView2 (part of Windows 11)
- To build the MSIX package: the Windows SDK
- For the page previews: Python 3 and Google Chrome (set `CHROME_PATH` if Chrome isn't in `/Applications`)

There is no npm step. The core library and the previews work on any system. The app itself is meant for Windows; on other systems the Windows layer is replaced by stand-ins (notifications are printed), which is handy for UI work but proves nothing about Windows.

### Build and run

```bash
git clone https://github.com/MuslimSalat/muslimsalat-windows.git
cd muslimsalat-windows
cargo run -p muslimsalat
```

To build an MSIX you can install on your own PC (Windows, PowerShell):

```powershell
./packaging/build-msix.ps1 -TestSign
```

`-TestSign` signs the package with a self-made certificate. Store packages are signed by the Microsoft Store when the maintainers publish them, so you never need a signing key to build or contribute.

### Run the tests

```bash
cargo test -p ms-core
python3 tools/preview/render.py   # redraws docs/screens/ from the real pages
```

Debug builds read `MS_CLOCK_OFFSET`, `MS_MUTE`, `MS_DATA_DIR` and `MS_API_BASE`, so you can try a prayer time without waiting for it. `--show flyout|settings|qibla|welcome` opens a window at start. See [docs/BUILDING.md](docs/BUILDING.md) for details.

**Status:** the core is tested, but the app hasn't yet been run on a real Windows PC. If you have one, the checklist in [docs/BUILDING.md](docs/BUILDING.md) is the most useful place to help.

## Project structure

```
crates/core      The rules, with no OS in them: API, cache, schedule, alert engine, views, tray icon (all unit tests)
crates/platform  What the app asks of Windows: notifications, quiet hours, location, start-up, Store
src-tauri        The app: tray, windows, audio, network, the one-second clock loop
ui               The pages: flyout, settings, first run, countdown pill
assets/audio     Adhan, Fajr adhan, takbir and chime
packaging        MSIX manifest, icons, build script, Store listing drafts
design           Sources for the design boards in docs/design
tools            Preview renderer and icon, chime and MSIX asset helpers
```

## How it works

Prayer times come from the [MuslimSalat](https://muslimsalat.com) API. The app fetches a month ahead, caches it, and checks the clock every second from the cache, so alerts keep working offline. If the PC wakes more than 2 minutes after a prayer, it shows a notification without sound. When the app is quit, it can hand backup notifications to Windows.

A few rules worth knowing before you change anything:

- **Local mosque first.** Don't send a `method` or `asr` value unless the user picked one. Without them, the API uses the local mosque's own timetable, and the app shows its name ("Times: Regent's Park Mosque").
- **Times are local to the place**, not the PC's time zone.
- **The app plays the adhan itself**, not Windows, so Stop really stops it. Fajr has its own recording (`assets/audio/adhan-fajr.mp3`); the choice is `Clip::for_prayer` in `src-tauri/src/audio.rs`.
- **The API key** in `crates/core/src/config.rs` identifies this app. It isn't a secret. If you publish your own build, please ask for your own key at info@muslimsalat.com.
- **API quirks** (handled in `crates/core/src/api.rs`): dates come unpadded (`2026-12-6`), times look like `6:05 am`, an unknown place comes back with `status_valid: 0`, and far-north summer times can roll past midnight, so each day is ordered around Dhuhr.

## Contributing

Contributions are welcome: bug reports, fixes, testing on Windows and new features.

1. Open an issue first for anything bigger than a small fix, so we can agree on the approach.
2. Keep pull requests focused on one change.
3. Run `cargo test -p ms-core` before you push. For UI changes, run `python3 tools/preview/render.py` and look at the pages in `docs/screens/`.

Keep the rules in `crates/core` free of Windows code, so they stay testable anywhere.

## Design

The design boards are in [`docs/design`](docs/design), and the design notes are in [docs/DESIGN.md](docs/DESIGN.md). To regenerate the boards, run `python3 design/gen_mockups.py && python3 design/render_boards.py` (needs Google Chrome). Two known drawing faults in the boards shouldn't be copied: the tray previews on board 5 are white on a light ground, and the "Pin it once" box on board 1 runs past the margin.

<details>
<summary>Show the design boards</summary>

| | |
|:-:|:-:|
| Tray<br><img src="docs/design/01-main.png" width="380"> | Flyout<br><img src="docs/design/02-flyout.png" width="380"> |
| Notifications<br><img src="docs/design/03-toasts.png" width="380"> | First run<br><img src="docs/design/04-firstrun.png" width="380"> |
| Settings<br><img src="docs/design/05-settings.png" width="380"> | Qibla and search<br><img src="docs/design/06-qiblasearch.png" width="380"> |
| Offline and errors<br><img src="docs/design/07-states.png" width="380"> | Updates and notices<br><img src="docs/design/09-updates.png" width="380"> |
| Features and stack<br><img src="docs/design/08-plan.png" width="380"> | |

</details>

## MuslimSalat apps

[Android](https://github.com/MuslimSalat/muslimsalat-android) · [iPhone and iPad](https://github.com/MuslimSalat/muslimsalat-ios) · [Apple Watch](https://github.com/MuslimSalat/muslimsalat-apple-watch) · [Wear OS](https://github.com/MuslimSalat/muslimsalat-wear-os) · [Mac](https://github.com/MuslimSalat/muslimsalat-macos) · **Windows** · [ChromeOS](https://github.com/MuslimSalat/muslimsalat-chromeos) · [Vision Pro](https://github.com/MuslimSalat/muslimsalat-vision-pro) · [Meta Quest](https://github.com/MuslimSalat/muslimsalat-quest) · [Meta glasses](https://github.com/MuslimSalat/muslimsalat-meta-glasses) · [WordPress](https://github.com/MuslimSalat/muslimsalat-wordpress)

## License

The code is licensed under [Apache 2.0](LICENSE). The fonts (Amiri, Fraunces) are under the SIL Open Font License, see [`ui/fonts/LICENSE-Amiri.txt`](ui/fonts/LICENSE-Amiri.txt) and [`ui/fonts/LICENSE-Fraunces.txt`](ui/fonts/LICENSE-Fraunces.txt). The adhan recordings aren't covered by the Apache license.

The MuslimSalat name and logo aren't covered by the license either. Please use a different name for your own builds.
