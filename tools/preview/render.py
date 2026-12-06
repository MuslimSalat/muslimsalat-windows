#!/usr/bin/env python3
"""Screenshots the app's real pages in headless Chrome, fed by the core library's own views of the
saved API answers. It shows the layout; it is not a test of Windows.

    python3 tools/preview/render.py [output folder]      (default: docs/screens)

CHROME_PATH points elsewhere if Chrome is not in /Applications."""
import functools, http.server, json, os, re, shutil, subprocess, sys, tempfile, threading

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
CHROME = os.environ.get("CHROME_PATH", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")


def frame(ident, title, page, w, h, scenario="today", section="", steps="", theme=""):
    return dict(id=ident, title=title, w=w, h=h, src=f"{page}.html?s={scenario}&id={ident}&do={steps}&theme={theme}{'#' + section if section else ''}")


def flyout(ident, title, h, **kw):
    return frame(ident, title, "flyout", 360, h, **kw)


SHEETS = {
    "flyout": [
        flyout("today", "Today, light", 640, scenario="today"),
        flyout("ramadan", "Ramadan, dark", 760, scenario="ramadan"),
        flyout("playing", "Adhan playing", 640, scenario="playing"),
        flyout("dubai", "Ramadan with its own Imsak", 760, scenario="ramadan-dubai"),
    ],
    "states": [
        flyout("offline", "Offline", 720, scenario="offline"),
        flyout("nodata", "Offline, nothing saved", 420, scenario="nodata"),
        flyout("loading", "Fetching", 420, scenario="loading"),
        flyout("noplace", "No place yet", 380, scenario="noplace"),
    ],
    "updates": [
        flyout("update", "Update available", 760, scenario="update"),
        flyout("required", "Please update", 760, scenario="required"),
        flyout("notice", "Notice, dark", 740, scenario="notice"),
        flyout("server", "Server error, dark", 720, scenario="server"),
    ],
    "qibla-and-pill": [
        flyout("qibla", "Qibla, dark", 600, scenario="today-dark", section="qibla"),
        flyout("menu", "Alert choices", 640, scenario="today", steps="click:Asr alert: Adhan"),
        frame("pill", "Countdown pill", "pill", 232, 44),
        frame("pillplay", "Pill during the adhan", "pill", 232, 44, scenario="playing"),
    ],
    "settings-1": [frame(s, s.title(), "settings", 860, 640, section=s) for s in ["location", "method", "asr", "alerts"]],
    "settings-2": [frame(s, s.title(), "settings", 860, 640, section=s) for s in ["ramadan", "display", "general"]]
                  + [frame("search", "Search result, dark", "settings", 860, 640, section="location", steps="search:springfield", theme="dark")],
    "first-run": [
        frame("w0", "Welcome", "welcome", 520, 660, scenario="fresh"),
        frame("w1", "Location", "welcome", 520, 660, scenario="today", steps="click:Get started"),
        frame("w2", "Alerts", "welcome", 520, 660, scenario="today", steps="click:Get started;click:Next"),
        frame("w3", "Summary", "welcome", 520, 660, scenario="today", steps="click:Get started;click:Next;click:Done"),
    ],
}


def layout(frames):
    wide = frames[0]["w"] > 400
    columns = 2 if wide else len(frames)
    rows = [frames[i:i + columns] for i in range(0, len(frames), columns)]
    width = max(sum(f["w"] + 24 for f in r) for r in rows) + 24
    height = sum(max(f["h"] for f in r) + 52 for r in rows) + 24
    cells = "".join(
        '<div style="display:flex;gap:24px;align-items:flex-start;margin-bottom:24px">' + "".join(
            f'<figure style="margin:0"><figcaption style="height:28px;font:700 13px system-ui;color:#1F1D18">{f["title"]}</figcaption>'
            f'<iframe src="{f["src"]}" width="{f["w"]}" height="{f["h"]}" style="border:0;display:block;border-radius:8px;box-shadow:0 6px 24px rgba(0,0,0,.18)"></iframe></figure>'
            for f in r) + "</div>"
        for r in rows)
    report = ("<script>const r={};addEventListener('message',e=>{r[e.data.name]=e.data;document.title=JSON.stringify(r)})</script>")
    return f'<!doctype html><meta charset="utf-8"><body style="margin:0;padding:24px;background:#EDEAE2">{report}{cells}', width, height


def main():
    out = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "docs", "screens"))
    os.makedirs(out, exist_ok=True)
    data = subprocess.run(["cargo", "run", "-q", "-p", "ms-core", "--example", "scenarios"], cwd=ROOT, capture_output=True, text=True, check=True).stdout
    with tempfile.TemporaryDirectory() as tmp:
        site = os.path.join(tmp, "site")
        shutil.copytree(os.path.join(ROOT, "ui"), site)
        shutil.copy(os.path.join(HERE, "mock.js"), site)
        open(os.path.join(site, "data.js"), "w").write("window.PREVIEW = " + data + ";")
        for name in os.listdir(site):
            if name.endswith(".html"):
                p = os.path.join(site, name)
                page = open(p).read().replace('<script src="common.js">', '<script src="data.js"></script><script src="mock.js"></script><script src="common.js">')
                open(p, "w").write(page)

        class Quiet(http.server.SimpleHTTPRequestHandler):
            def log_message(self, *args):
                pass

        server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), functools.partial(Quiet, directory=site))
        threading.Thread(target=server.serve_forever, daemon=True).start()
        base = f"http://127.0.0.1:{server.server_address[1]}"

        def chrome(*args):
            return subprocess.run([CHROME, "--headless", "--disable-gpu", "--no-default-browser-check", "--disable-features=WebAppInstall,PreinstalledWebAppInstall", "--hide-scrollbars", "--no-first-run",
                                   f"--user-data-dir={tmp}/profile", "--force-device-scale-factor=1", "--virtual-time-budget=6000",
                                   "--enable-logging=stderr", "--v=0", *args], capture_output=True, text=True, timeout=int(os.environ.get("CHROME_TIMEOUT", "120")))

        wanted = os.environ.get("SHEETS", "").split(",") if os.environ.get("SHEETS") else list(SHEETS)
        for name in wanted:
            html, w, h = layout(SHEETS[name])
            open(os.path.join(site, f"sheet-{name}.html"), "w").write(html)
            url = f"{base}/sheet-{name}.html"
            shot = chrome(f"--window-size={w},{h}", f"--screenshot={out}/{name}.png", url)
            errors = [l for l in shot.stderr.splitlines() if "CONSOLE" in l]
            dom = chrome(f"--window-size={w},{h}", "--dump-dom", url).stdout
            found = re.search(r"<title>(.*?)</title>", dom, re.S)
            print(name, f"{w}x{h}", found.group(1).replace("&amp;", "&") if found else "no report")
            for e in errors[:5]:
                print("  ", e[-300:])
        server.shutdown()


if __name__ == "__main__":
    sys.exit(main())
