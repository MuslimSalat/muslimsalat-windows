#!/usr/bin/env python3
"""Writes the static mockup artboards of the Windows app design canvas."""
import json, os

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "canvas", "project")
os.makedirs(OUT, exist_ok=True)

LOGO = "/_blob/902158c233663931afc6b691d0032dc9"
Q = {"body": "/_blob/aadbd13bf2803a8701cf78a246c84f17", "rete": "/_blob/71de20a0378788c341019600482add66",
     "throne": "/_blob/13f7dc4b7ed759586ee1dfcafc787a9a", "kaaba": "/_blob/84f568e1d49e77a3c68e7f60b5407997",
     "needle": "/_blob/a530eabdadf7ce872c74663aad69c4e6", "hub": "/_blob/8e34685bcfef522856028839e1fbaf9f"}

UI = "'Segoe UI Variable Text','Segoe UI',Inter,system-ui,sans-serif"
SERIF = "Fraunces,Georgia,serif"

LIGHT = dict(bg="#FBFAF6", card="#FFFFFF", ink="#1F1D18", muted="#5E5A50", line="#E7E2D6", gold="#B8860B",
             goldtext="#7A5A0C", soft="#FBF3DE", goldline="#E4C56E", ok="#1E5A2B", okbg="#EAF4EC", onGold="#1A1400")
DARK = dict(bg="#10172E", card="#1A2342", ink="#F3F1EA", muted="#AEB6C8", line="#2C3658", gold="#E8B83A",
            goldtext="#E8B83A", soft="#2E2A24", goldline="#6B5520", ok="#9BD3AA", okbg="#173323", onGold="#1A1400")


def svg(d, size=16, color="currentColor", width=1.7, fill="none", label=None):
    a = f'role="img" aria-label="{label}"' if label else 'aria-hidden="true"'
    return (f'<svg {a} width="{size}" height="{size}" viewBox="0 0 24 24" fill="{fill}" stroke="{color}" '
            f'stroke-width="{width}" stroke-linecap="round" stroke-linejoin="round" style="flex:none">{d}</svg>')

I = {
    "adhan": '<path d="M4 10v4h3l5 4V6L7 10H4z"/><path d="M15.5 9a4 4 0 0 1 0 6"/><path d="M18 6.5a8 8 0 0 1 0 11"/>',
    "chime": '<path d="M6 16V11a6 6 0 0 1 12 0v5l1.5 2h-15L6 16z"/><path d="M10 21h4"/>',
    "silent": '<path d="M4 6h16v10H9l-5 4V6z"/>',
    "off": '<path d="M6 12h12"/>',
    "gear": '<circle cx="12" cy="12" r="3"/><path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M5.6 18.4l2.1-2.1M16.3 7.7l2.1-2.1"/>',
    "pin": '<path d="M9 4h6l-1 6 3 3H7l3-3-1-6z"/><path d="M12 13v7"/>',
    "chev": '<path d="M6 9l6 6 6-6"/>',
    "up": '<path d="M6 15l6-6 6 6"/>',
    "back": '<path d="M15 6l-6 6 6 6"/>',
    "qibla": '<circle cx="12" cy="12" r="9"/><path d="M15.5 8.5l-2 5-5 2 2-5z"/>',
    "pause": '<path d="M9 5v14M15 5v14"/>',
    "pill": '<rect x="3" y="8" width="18" height="8" rx="4"/>',
    "search": '<circle cx="11" cy="11" r="7"/><path d="M20 20l-4-4"/>',
    "loc": '<path d="M12 21s7-6.2 7-11a7 7 0 0 0-14 0c0 4.8 7 11 7 11z"/><circle cx="12" cy="10" r="2.5"/>',
    "close": '<path d="M6 6l12 12M18 6L6 18"/>',
    "min": '<path d="M5 12h14"/>',
    "warn": '<path d="M12 4l9 16H3z"/><path d="M12 10v4M12 17v.5"/>',
    "cloudoff": '<path d="M7 18h10a4 4 0 0 0 1.6-7.7A6 6 0 0 0 9 7"/><path d="M6 10a4 4 0 0 0 1 8M4 4l16 16"/>',
    "wifi": '<path d="M3 9a14 14 0 0 1 18 0M6.5 12.5a9 9 0 0 1 11 0M10 16a4 4 0 0 1 4 0"/><path d="M12 19.5v.1"/>',
    "check": '<path d="M5 12l5 5 9-10"/>',
    "plus": '<path d="M12 5v14M5 12h14"/>',
    "down": '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>',
    "info": '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8v.5"/>',
}


def mark(size=16, ink="#FFFFFF", sun="#E8B83A", off=False):
    """The tray mark: the sun's path over a dome, drawn for 16 px."""
    s = (f'<svg aria-hidden="true" width="{size}" height="{size}" viewBox="0 0 16 16" style="flex:none">'
         f'<path d="M1.6 9A6.4 6.4 0 0 1 14.4 9" fill="none" stroke="{ink}" stroke-width="1.2" stroke-linecap="round"/>'
         f'<circle cx="12.5" cy="4.5" r="2.4" fill="{sun}"/>'
         f'<path d="M4.4 13.2c-1-1.8 0-2.9 1.9-3.7C7.3 9.1 7.9 8.5 8 7.4c.1 1.1.7 1.7 1.7 2.1 1.9.8 2.9 1.9 1.9 3.7z" fill="{ink}"/>'
         f'<rect x="3.6" y="13.9" width="8.8" height="1.5" rx=".75" fill="{ink}"/>')
    if off:
        s += f'<path d="M2 2l12 12" stroke="{ink}" stroke-width="1.6" stroke-linecap="round"/>'
    return s + "</svg>"


def tray(kind, taskbar="dark", size=16):
    """One notification-area icon state, drawn on a 16 px grid and scaled."""
    ink = "#FFFFFF" if taskbar == "dark" else "#111111"
    sun = "#E8B83A" if taskbar == "dark" else "#9A6F00"
    if kind == "mark":
        return mark(size, ink, sun)
    if kind == "muted":
        return mark(size, ink, sun, off=True)
    base = f'<svg role="img" aria-label="tray icon {kind}" width="{size}" height="{size}" viewBox="0 0 16 16" style="flex:none">'
    num = lambda t, c, y=11.6, fs=12: f'<text x="8" y="{y}" text-anchor="middle" font-family="Segoe UI,Inter,sans-serif" font-weight="700" font-size="{fs}" letter-spacing="-.6" fill="{c}">{t}</text>'
    if kind in ("45", "9"):
        return base + num(kind, ink) + f'<rect x="1" y="13.8" width="14" height="1.8" rx=".9" fill="{ink}" opacity=".28"/><rect x="1" y="13.8" width="9" height="1.8" rx=".9" fill="{sun}"/></svg>'
    if kind == "1h":
        return base + num("1h", ink, fs=11.5) + f'<rect x="1" y="13.8" width="14" height="1.8" rx=".9" fill="{ink}" opacity=".28"/><rect x="1" y="13.8" width="5" height="1.8" rx=".9" fill="{sun}"/></svg>'
    if kind == "soon":
        return base + '<rect width="16" height="16" rx="3.5" fill="#E8B83A"/>' + num("12", "#1A1400", y=12.2) + "</svg>"
    if kind == "adhan":
        return base + '<rect width="16" height="16" rx="3.5" fill="#E8B83A"/><rect x="4.8" y="4.8" width="6.4" height="6.4" rx="1" fill="#1A1400"/></svg>'
    if kind == "alert":
        return base + mark(16, ink, sun)[mark(16, ink, sun).index(">") + 1:-6] + '<circle cx="12.5" cy="12" r="3.8" fill="#E0662E"/><rect x="12" y="9.8" width="1.1" height="2.8" fill="#fff"/><rect x="12" y="13.2" width="1.1" height="1.1" fill="#fff"/></svg>'
    raise ValueError(kind)


def box(inner, style=""):
    return f'<div style="{style}">{inner}</div>'


def col(inner, gap=8, style=""):
    return f'<div style="display:flex;flex-direction:column;gap:{gap}px;{style}">{inner}</div>'


def row(inner, gap=8, style=""):
    return f'<div style="display:flex;align-items:center;gap:{gap}px;{style}">{inner}</div>'


def t(text, size=13, color="inherit", weight=400, style=""):
    return f'<span style="font-size:{size}px;line-height:1.4;color:{color};font-weight:{weight};{style}">{text}</span>'


def label(title, note="", color="#1F1D18"):
    return col(t(title, 15, color, 700) + (t(note, 12.5, "#55514A") if note else ""), 2)


def page(name, title, w, h, inner, bg="#EDEAE2"):
    html = f'''<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title}</title>
<script src="./support.js"></script>
</head>
<body>
<x-dc>
<helmet>
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Amiri:wght@700&amp;family=Fraunces:opsz,wght@9..144,600&amp;family=Inter:wght@400;500;600;700&amp;display=swap">
<style>body{{margin:0}} a{{color:#7A5A0C}} a:hover{{color:#1F1D18}} button{{font:inherit;cursor:pointer}}</style>
</helmet>
<div style="width:{w}px;height:{h}px;box-sizing:border-box;padding:40px;background:{bg};color:#1F1D18;font-family:{UI};overflow:hidden;display:flex;flex-direction:column;gap:28px">
{inner}
</div>
</x-dc>
<script type="text/x-dc" data-dc-script data-props='{{"$preview":{{"width":{w},"height":{h}}}}}'>
class Component extends DCLogic {{
renderVals() {{ return {{}}; }}
}}
</script>
</body>
</html>
'''
    open(os.path.join(OUT, name), "w").write(html)


def head(title, sub):
    return col(f'<h1 style="margin:0;font:600 30px/1.2 {SERIF}">{title}</h1>' + t(sub, 14, "#55514A", style="max-width:920px"), 6)


# ---------------------------------------------------------------- taskbars
def taskbar(os_, theme, icon="1h", width=580, extra=""):
    dark = theme == "dark"
    h = 48 if os_ == 11 else 40
    bg = ("#1F1F1F" if dark else "#EEF1F6") if os_ == 11 else ("#101010" if dark else "#E9E9E9")
    ink = "#FFFFFF" if dark else "#111111"
    chip = lambda: f'<div style="width:24px;height:24px;border-radius:{6 if os_ == 11 else 2}px;background:{ink};opacity:.16"></div>'
    left = row(chip() * 6, 12 if os_ == 11 else 16)
    right = row(svg(I["up"], 14, ink) + f'<div style="width:24px;height:{h-12}px;display:flex;align-items:center;justify-content:center;border-radius:4px;background:{"rgba(255,255,255,.10)" if dark else "rgba(0,0,0,.07)"}">{tray(icon, theme, 16)}</div>'
                + svg(I["wifi"], 16, ink) + svg(I["adhan"], 16, ink)
                + col(t("12:25 PM", 11.5, ink) + t("12/6/2026", 11.5, ink), 0, "align-items:flex-end"), 10)
    return f'<div style="width:{width}px;height:{h}px;box-sizing:border-box;padding:0 12px;display:flex;align-items:center;justify-content:space-between;background:{bg};border-radius:6px;border:1px solid {"#333" if dark else "#CFD3DA"};{extra}">{left}{right}</div>'


def icon_tile(kind, name, note):
    def on(theme):
        bg = "#1F1F1F" if theme == "dark" else "#EEF1F6"
        return f'<div style="display:flex;align-items:center;justify-content:center;gap:12px;background:{bg};border-radius:8px;height:80px;width:86px;flex-direction:column">{tray(kind, theme, 48)}{tray(kind, theme, 16)}</div>'
    return col(row(on("dark") + on("light"), 6) + t(name, 13, "#1F1D18", 700) + t(note, 12, "#55514A"), 6, "width:178px")


def pill(theme, text, sub, frac=62, playing=False):
    c = DARK if theme == "dark" else LIGHT
    right = (f'<button type="button" style="min-height:26px;padding:0 12px;border:0;border-radius:999px;background:{c["gold"]};color:{c["onGold"]};font-weight:700;font-size:12px">Stop</button>' if playing else t(sub, 13, c["goldtext"], 700, "font-variant-numeric:tabular-nums"))
    return (f'<div style="display:inline-flex;flex-direction:column;border-radius:999px;overflow:hidden;background:{c["bg"]};border:1px solid {c["line"]};box-shadow:0 8px 22px rgba(0,0,0,.28)">'
            + row(mark(16, c["ink"], c["gold"]) + t(text, 13, c["ink"], 600) + right, 10, "padding:8px 14px 7px")
            + f'<div style="height:3px;margin:0 18px 0;background:{c["line"]}"><div style="width:{frac}%;height:3px;background:{c["gold"]}"></div></div></div>')


def menu(items, theme="dark"):
    c = dict(bg="#2B2B2B", ink="#FFFFFF", line="#454545", muted="#B9B9B9") if theme == "dark" else dict(bg="#F9F9F9", ink="#111", line="#DDD", muted="#555")
    out = ""
    for it in items:
        if it == "-":
            out += f'<div style="height:1px;background:{c["line"]};margin:4px 0"></div>'
        else:
            a, b = (it + ("",))[:2] if isinstance(it, tuple) else (it, "")
            out += row(t(a, 13, c["ink"]) + t(b, 12, c["muted"]), 24, "justify-content:space-between;padding:6px 14px")
    return f'<div style="width:272px;padding:5px 0;background:{c["bg"]};border:1px solid {c["line"]};border-radius:8px;box-shadow:0 10px 30px rgba(0,0,0,.3)">{out}</div>'


# ---------------------------------------------------------------- board 1: tray
bars = ""
for os_, th, name in ((11, "dark", "Windows 11 · dark"), (11, "light", "Windows 11 · light"), (10, "dark", "Windows 10 · dark"), (10, "light", "Windows 10 · light")):
    bars += col(t(name, 12.5, "#1F1D18", 700) + taskbar(os_, th), 6)

icons = row(
    icon_tile("45", "Countdown, minutes", "Under 1 hour: minutes left. Gold bar = how far through the current prayer.")
    + icon_tile("1h", "Countdown, hours", "1 hour or more: whole hours. Exact h:mm is in the tooltip, pill and flyout.")
    + icon_tile("soon", "Soon", "Last 15 minutes: gold badge.")
    + icon_tile("adhan", "Adhan playing", "Gold with a stop square. Stop is in the toast, flyout and menu.")
    + icon_tile("mark", "Icon only", "The sun’s path over a dome.")
    + icon_tile("muted", "Sounds paused", "Also shown while you paused sounds."), 22, "align-items:flex-start;flex-wrap:wrap")

tooltip = ('<div style="display:inline-block;padding:8px 12px;border-radius:6px;background:#2B2B2B;border:1px solid #4A4A4A;color:#fff;font-size:12.5px;line-height:1.5">'
           'Asr in 1 h 12 min · 1:37 PM<br>London · 26 Jumada al-Akhirah</div>')

pills = col(pill("dark", "Asr 1:37 PM", "1:12", 28) + pill("light", "Asr 1:37 PM", "1:12", 28) + pill("dark", "Adhan · Dhuhr", "", 20, True), 10, "align-items:flex-start")

overflow = ('<div style="width:236px;background:#2B2B2B;border:1px solid #4A4A4A;border-radius:8px;padding:12px;color:#fff">'
            + col(row(tray("45", "dark", 16) + '<div style="width:16px;height:16px;border-radius:3px;background:#777"></div><div style="width:16px;height:16px;border-radius:3px;background:#666"></div>', 22)
                  + t("New tray icons start here, behind ^. Windows does not let an app pin itself: drag the icon onto the taskbar once.", 12, "#E8E8E8"), 10) + "</div>")

page("Main.dc.html", "Tray icon, tooltip, pill and menu", 1280, 960,
     head("1 · The tray: where the app lives", "No window opens at start. Windows tray icons cannot show text, only a 16 px picture (20–32 px on high-DPI screens), so the app redraws it each minute. Each state is shown large and at true size.")
     + f'<div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px">{bars}</div>'
     + col(label("Icon states", "Dark and light taskbar follow the Windows theme, not the app theme.") + icons, 12)
     + row(col(label("Tooltip", "Hover, for the exact time.") + tooltip, 10, "width:270px")
           + col(label("Countdown pill (optional, off by default)", "Name + time + countdown above the clock. Drag anywhere; hides in full screen.") + pills, 10, "width:320px")
           + col(label("Right-click menu") + menu([("Open", "or left-click"), "-", ("Asr 1:37 PM", "in 1:12"), ("Stop adhan", "while playing"), ("Pause sounds", "1 h · until tomorrow ›"), ("✓ Countdown pill",), ("Qibla",), ("Settings…",), "-", ("Quit",)]), 10, "width:280px")
           + col(label("Pin it once", "First run explains this.") + overflow, 10, "width:240px"), 28, "align-items:flex-start"))


# ---------------------------------------------------------------- flyout
def prow(c, name, time, state="", mode="adhan", sub=""):
    bg, col_, w = "transparent", c["ink"], 500
    if state == "past":
        col_ = c["muted"]
    if state == "now":
        bg, col_, w = c["soft"], c["goldtext"], 700
    if state == "next":
        w = 700
    border = f'border:1px solid {c["goldline"] if state == "next" else "transparent"};'
    tag = {"now": "now", "next": "next"}.get(state, "")
    icon = svg(I[mode], 16, c["muted"] if state == "past" else c["goldtext"]) if mode else ""
    btn = (f'<button type="button" aria-label="{name} alert: {mode}" style="width:32px;height:30px;display:flex;align-items:center;justify-content:center;border:0;border-radius:6px;background:transparent">{icon}</button>' if mode else '<span style="width:32px"></span>')
    left = col(row(t(name, 14, col_, w) + (t(tag, 10.5, c["goldtext"], 700, "text-transform:uppercase;letter-spacing:.06em") if tag else ""), 8) + (t(sub, 11.5, c["muted"]) if sub else ""), 0)
    return row(left + row(t(time, 14, col_, w, "font-variant-numeric:tabular-nums") + btn, 6), 8, f"justify-content:space-between;padding:3px 6px 3px 12px;min-height:34px;border-radius:10px;background:{bg};{border}")


def hero(c, kicker, name, time, count, frac, foot):
    return (f'<div style="background:{c["card"]};border:1px solid {c["line"]};border-radius:16px;padding:14px 16px">'
            + row(t(kicker, 11.5, c["muted"], 700, "text-transform:uppercase;letter-spacing:.08em") + t(time, 13, c["goldtext"], 700), 8, "justify-content:space-between")
            + f'<div style="font:600 21px/1.3 {SERIF};color:{c["ink"]}">{name}</div>'
            + f'<div style="font:600 46px/1.1 {SERIF};color:{c["ink"]};font-variant-numeric:tabular-nums">{count}</div>'
            + f'<div style="height:4px;border-radius:2px;background:{c["line"]};margin:6px 0"><div style="width:{frac}%;height:4px;border-radius:2px;background:{c["gold"]}"></div></div>'
            + t(foot, 11.5, c["muted"]) + "</div>")


def toggles(c, items):
    return row("".join(f'<button type="button" style="flex:1 1 0;min-height:48px;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:2px;border-radius:10px;border:1px solid {c["goldline"] if on else c["line"]};background:{c["soft"] if on else c["card"]};color:{c["ink"]};font-size:11.5px">{svg(I[i], 16, c["goldtext"])}{n}</button>' for i, n, on in items), 8)


def flyout(theme, body, place="London, United Kingdom", method="Times: Regent’s Park Mosque (London Central Mosque)", radius=8, h=None):
    c = DARK if theme == "dark" else LIGHT
    iconbtn = lambda i, n: f'<button type="button" aria-label="{n}" style="width:32px;height:32px;border:0;background:transparent;border-radius:6px;display:flex;align-items:center;justify-content:center">{svg(I[i], 17, c["muted"])}</button>'
    header = col(row(row(t(place, 14, c["ink"], 700) + svg(I["chev"], 14, c["muted"]), 4) + row(iconbtn("pin", "Keep open") + iconbtn("gear", "Settings"), 0), 8, "justify-content:space-between") + t(method, 11.5, c["muted"]), 0)
    hs = f"height:{h}px;" if h else ""
    return f'<div style="width:360px;{hs}box-sizing:border-box;padding:12px 14px 14px;display:flex;flex-direction:column;gap:10px;background:{c["bg"]};border:1px solid {c["line"]};border-radius:{radius}px;box-shadow:0 18px 44px rgba(0,0,0,.28)">{header}{body}</div>'


def normal(theme):
    c = DARK if theme == "dark" else LIGHT
    rows = (prow(c, "Fajr", "6:05 AM", "past") + prow(c, "Sunrise", "7:47 AM", "past", "off") + prow(c, "Dhuhr", "11:57 AM", "now")
            + prow(c, "Asr", "1:37 PM", "next") + prow(c, "Maghrib", "3:55 PM") + prow(c, "Isha", "5:33 PM", "", "chime"))
    return flyout(theme, hero(c, "Next prayer", "Asr", "1:37 PM", "1:12:04", 28, "Sunday 6 December · 26 Jumada al-Akhirah 1448")
                  + col(rows, 2) + toggles(c, [("pause", "Pause sounds", False), ("pill", "Pill", False), ("qibla", "Qibla 119°", False)]))


def ramadan():
    c = DARK
    banner = row(f'<svg aria-hidden="true" width="18" height="18" viewBox="0 0 24 24" style="flex:none"><path d="M15 3a9 9 0 1 0 6 13A7.5 7.5 0 0 1 15 3z" fill="{c["gold"]}"/></svg>' + t("Ramadan 5", 14, c["goldtext"], 700) + t("Iftar today 5:13 PM", 12, c["muted"]), 8, f'padding:8px 12px;border-radius:10px;background:{c["soft"]};border:1px solid {c["goldline"]}')
    rows = (prow(c, "Suhoor reminder", "5:10 AM", "past", "chime") + prow(c, "Fajr · Imsak", "5:40 AM", "past", "adhan", "Fajr ends suhoor") + prow(c, "Sunrise", "7:18 AM", "past", "off")
            + prow(c, "Jumu’ah", "12:20 PM", "past") + prow(c, "Asr", "2:43 PM", "now") + prow(c, "Iftar — Maghrib", "5:13 PM", "next") + prow(c, "Isha", "6:43 PM"))
    return flyout("dark", banner + hero(c, "Next", "Iftar — Maghrib", "5:13 PM", "0:43:20", 71, "Friday 12 February · 5 Ramadan 1448") + col(rows, 2)
                  + toggles(c, [("pause", "Pause sounds", False), ("pill", "Pill", True), ("qibla", "Qibla 119°", False)]))


def playing():
    c = LIGHT
    card = (f'<div style="background:{c["card"]};border:2px solid {c["gold"]};border-radius:16px;padding:18px 16px;display:flex;flex-direction:column;gap:10px;align-items:center;text-align:center">'
            + t("Adhan playing", 11.5, c["goldtext"], 700, "text-transform:uppercase;letter-spacing:.08em")
            + f'<div style="font:600 40px/1.1 {SERIF};color:{c["ink"]}">Dhuhr</div>'
            + f'<div style="font:700 30px/1.5 Amiri,serif;color:{c["ink"]}" dir="rtl" lang="ar">الله أكبر</div>'
            + t("11:57 AM · London", 13, c["muted"])
            + f'<div style="width:100%;height:4px;border-radius:2px;background:{c["line"]}"><div style="width:21%;height:4px;background:{c["gold"]}"></div></div>'
            + row(t("0:42", 11.5, c["muted"]) + t("3:21", 11.5, c["muted"]), 0, "justify-content:space-between;width:100%")
            + f'<button type="button" style="width:100%;min-height:48px;border:0;border-radius:12px;background:{c["gold"]};color:{c["onGold"]};font-weight:700;font-size:16px">Stop adhan</button>'
            + row(svg(I["adhan"], 16, c["muted"]) + f'<div style="width:170px;height:4px;background:{c["line"]};border-radius:2px"><div style="width:70%;height:4px;background:{c["gold"]}"></div></div>' + t("70%", 11.5, c["muted"]), 10)
            + "</div>")
    rows = prow(c, "Dhuhr", "11:57 AM", "now") + prow(c, "Asr", "1:37 PM", "next") + prow(c, "Maghrib", "3:55 PM")
    return flyout("light", card + col(rows, 2) + t("Next: Asr in 1:39. Esc also stops the adhan.", 11.5, c["muted"]))


modemenu = menu([("Asr alert", ""), "-", ("● Adhan",), ("○ Chime",), ("○ Silent notification",), ("○ Off",), "-", ("Set all prayers…",)], "light")

page("Flyout.dc.html", "Flyout: normal, Ramadan and adhan playing", 1280, 1260,
     head("2 · The flyout (left-click the tray icon)", "360 px, anchored above the tray, closes when you click elsewhere or press Esc. The next prayer is the hero; the current one is gold; past ones are dimmed. Real London times from the API.")
     + row(col(label("Normal · light") + normal("light"), 10) + col(label("Ramadan · dark", "Turns on by itself from the Hijri date.") + ramadan(), 10) + col(label("Adhan playing", "Opens by itself only if you click; never steals focus.") + playing(), 10), 60, "align-items:flex-start")
     + row(col(label("Alert button on each row") + modemenu, 8) + col(label("Notes on the rows")
           + t("• Friday: Dhuhr is labelled Jumu’ah.<br>• Where the country’s practice puts Imsak before Fajr (e.g. UAE: Imsak 5:28, Fajr 5:38), Imsak gets its own row and chime.<br>• Where Imsak equals Fajr (e.g. UK), one row and one alert: the Fajr adhan.<br>• Iftar is the Maghrib row, relabelled; it never fires twice.<br>• Windows 10: same content, square window corners.", 13, "#1F1D18", style="line-height:1.8"), 8, "max-width:620px"), 60, "align-items:flex-start"))


# ---------------------------------------------------------------- toasts
def toast(title, body, buttons=("Stop adhan", "Open"), theme="dark", note="", sub=""):
    c = dict(bg="#2B2B2B", ink="#FFFFFF", muted="#C4C4C4", line="#454545", btn="#3A3A3A") if theme == "dark" else dict(bg="#F7F7F7", ink="#111111", muted="#505050", line="#DADADA", btn="#FFFFFF")
    top = row(row(mark(16, c["ink"], "#E8B83A" if theme == "dark" else "#9A6F00") + t("MuslimSalat", 12, c["ink"]), 8) + svg(I["close"], 12, c["muted"]), 8, "justify-content:space-between")
    btns = row("".join(f'<button type="button" style="flex:1 1 0;min-height:32px;border-radius:4px;border:1px solid {c["line"]};background:{"#E8B83A" if b.startswith("Stop") else c["btn"]};color:{"#1A1400" if b.startswith("Stop") else c["ink"]};font-size:13px;font-weight:{700 if b.startswith("Stop") else 400}">{b}</button>' for b in buttons), 8) if buttons else ""
    inner = col(top + col(t(title, 14.5, c["ink"], 700) + t(body, 13, c["muted"]) + (t(sub, 12, c["muted"]) if sub else ""), 2) + btns, 10)
    card = f'<div style="width:364px;box-sizing:border-box;padding:12px 14px 14px;background:{c["bg"]};border:1px solid {c["line"]};border-radius:8px;box-shadow:0 10px 28px rgba(0,0,0,.25)">{inner}</div>'
    return col(card + (t(note, 12, "#55514A", style="max-width:364px") if note else ""), 6)


page("Toasts.dc.html", "Toast notifications", 1280, 960,
     head("3 · Notifications", "Real Windows notifications. The adhan itself is played by the app (from the bundled recording), so Stop really stops it; clicking the notification stops it too.")
     + f'<div style="display:grid;grid-template-columns:repeat(3,364px);gap:28px 38px;align-items:start">'
     + toast("Dhuhr · 11:57 AM", "London · adhan playing", note="Dismissing or clicking the notification stops the adhan.")
     + toast("Fajr · 6:05 AM", "Prayer is better than sleep", theme="light", note="Slot for a Fajr recording with “as-salatu khayrun min an-nawm”. Until you supply one, the single recording plays.")
     + toast("Iftar — Maghrib · 5:13 PM", "Time to break your fast", sub="Ramadan 5", note="One alert only, with the Maghrib adhan. Friday Dhuhr reads “Jumu’ah”.")
     + toast("Suhoor ends in 30 minutes", "Imsak 5:28 AM · Fajr 5:38 AM", ("OK",), "light", "Chime only. Never an adhan. (Dubai times.)")
     + toast("Imsak — stop eating soon", "Fajr ends suhoor at 5:38 AM", ("OK",), note="Chime. Only where Imsak is earlier than Fajr.")
     + toast("Asr in 10 minutes", "1:37 PM · London", ("OK",), "light", "Optional reminder, off by default. Never the adhan.")
     + toast("Dhuhr was at 11:57 AM", "Your PC was asleep · 43 minutes ago", ("Open",), note="After sleep, hibernation or a clock change: more than 2 minutes late = this notice, never a late adhan. Several missed prayers give one notice.")
     + toast("Maghrib · 3:55 PM", "Delivered quietly: Do not disturb is on", ("Open",), "light", "No sound, no pop-up: Windows files it in the notification centre. Unless you turn on “Let the adhan break through”, which Windows must also allow.")
     + toast("Isha · 5:33 PM", "MuslimSalat is closed · tap to open", ("Open",), note="Backup: if you quit the app, Windows still shows prayers scheduled up to a week ahead, with a short takbir clip (≤ 30 s). To be proven on real Windows.")
     + "</div>")


# ---------------------------------------------------------------- windows
def win(title, body, w, h=None, theme="light", pad=24):
    c = DARK if theme == "dark" else LIGHT
    bar = row(row(mark(16, c["ink"], c["gold"]) + t(title, 12, c["ink"]), 8) + row(svg(I["min"], 14, c["muted"]) + svg(I["close"], 14, c["muted"]), 22), 8, "justify-content:space-between;height:34px;padding:0 14px")
    hs = f"height:{h}px;" if h else ""
    return f'<div style="width:{w}px;{hs}display:flex;flex-direction:column;background:{c["bg"]};border:1px solid {c["line"]};border-radius:8px;box-shadow:0 16px 40px rgba(0,0,0,.2);overflow:hidden">{bar}<div style="flex:1;display:flex;flex-direction:column;gap:12px;padding:{pad}px">{body}</div></div>'


def btn(text, c, primary=False, grow=False):
    return f'<button type="button" style="min-height:40px;{"flex:1;" if grow else ""}padding:0 18px;border-radius:10px;border:1px solid {c["gold"] if primary else c["line"]};background:{c["gold"] if primary else c["card"]};color:{c["onGold"] if primary else c["ink"]};font-weight:600;font-size:13.5px">{text}</button>'


def choice(c, title, note, on=False):
    dot = f'<span style="width:16px;height:16px;box-sizing:border-box;border-radius:50%;border:{"5px solid " + c["gold"] if on else "1.5px solid " + c["muted"]};flex:none;margin-top:2px"></span>'
    return f'<div style="display:flex;gap:10px;padding:11px 12px;border-radius:16px;background:{c["soft"] if on else c["card"]};border:1px solid {c["goldline"] if on else c["line"]}">{dot}{col(t(title, 13.5, c["ink"], 700) + t(note, 12, c["muted"]), 1)}</div>'


def h2(text, c, size=24):
    return f'<h2 style="margin:0;font:600 {size}px/1.2 {SERIF};color:{c["ink"]}">{text}</h2>'


def switch(c, on):
    return f'<button type="button" role="switch" aria-checked="{"true" if on else "false"}" aria-label="switch" style="width:40px;height:20px;box-sizing:border-box;padding:2px;border-radius:999px;border:1px solid {c["gold"] if on else c["muted"]};background:{c["gold"] if on else "transparent"};display:flex;justify-content:{"flex-end" if on else "flex-start"};flex:none"><span style="width:14px;height:14px;border-radius:50%;background:{c["onGold"] if on else c["muted"]}"></span></button>'


c = LIGHT
dots = lambda n: row("".join(f'<span style="width:{18 if i == n else 6}px;height:6px;border-radius:3px;background:{c["gold"] if i == n else c["line"]}"></span>' for i in range(3)), 6, "justify-content:center")
W = 278
first = (
    win("Welcome", f'<img src="{LOGO}" alt="MuslimSalat logo" style="width:104px;height:104px;border-radius:24px;align-self:center">' + h2("Prayer times, quietly", c)
        + t("MuslimSalat lives by your clock. It calls the adhan on time, counts down to the next prayer and shows the Qibla.", 13, c["muted"])
        + '<div style="flex:1"></div>' + btn("Get started", c, True) + dots(0), W, 520, pad=20),
    win("Location", h2("Where are you?", c) + t("Only used to work out your prayer times.", 13, c["muted"])
        + btn("Use my location", c, True) + t("Windows will ask for permission.", 11.5, c["muted"])
        + row(t("or search for a city", 12, c["muted"]), 0, "justify-content:center")
        + row(svg(I["search"], 16, c["muted"]) + t("London", 13.5, c["ink"]), 8, f'padding:10px 12px;border:1px solid {c["goldline"]};border-radius:10px;background:{c["card"]}')
        + choice(c, "London, United Kingdom", "Times: Regent’s Park Mosque", True)
        + '<div style="flex:1"></div>' + row(btn("Back", c) + btn("Next", c, True, True), 8) + dots(1), W, 520, pad=20),
    win("Alerts", h2("How should it call you?", c, 19)
        + choice(c, "Adhan", "The full call at each prayer", True) + choice(c, "Chime", "A short ring") + choice(c, "Silent notification", "Message only")
        + t("A PC cannot vibrate, so that choice is hidden here.", 11.5, c["muted"])
        + row(btn("▶ Preview", c) + t("Notifications: on", 12, c["ok"], 600), 10)
        + '<div style="flex:1"></div>' + row(btn("Back", c) + btn("Done", c, True, True), 8) + dots(2), W, 520, pad=20),
    win("Ready", h2("All set", c)
        + col(t("Times: Regent’s Park Mosque (London Central Mosque)", 12, c["ink"], 700) + row(t("Method", 12.5, c["muted"]) + row(t("My local mosque", 12.5, c["ink"], 600) + t("Change", 12.5, c["goldtext"], 700), 8), 8, "justify-content:space-between")
              + row(t("Asr", 12.5, c["muted"]) + row(t("As my mosque", 12.5, c["ink"], 600) + t("Change", 12.5, c["goldtext"], 700), 8), 8, "justify-content:space-between")
              + row(t("Start with Windows", 12.5, c["ink"]) + switch(c, True), 8, "justify-content:space-between"), 10, f'padding:12px;border:1px solid {c["line"]};border-radius:16px;background:{c["card"]}')
        + col(t("Keep it in sight", 13.5, c["ink"], 700) + t("Click ^ by the clock and drag this icon onto the taskbar.", 12, c["muted"])
              + row(svg(I["up"], 16, c["ink"]) + t("→", 16, c["muted"]) + tray("45", "light", 24), 12, "justify-content:center;padding:8px") + btn("Open taskbar settings", c), 6, f'padding:12px;border:1px solid {c["goldline"]};border-radius:16px;background:{c["soft"]}')
        + '<div style="flex:1"></div>' + btn("Finish", c, True), W, 520, pad=20),
)
page("FirstRun.dc.html", "First-run setup", 1280, 720,
     head("4 · First run: three steps, then a summary", "The only time a window opens by itself. If location is refused or off in Windows, step 2 goes straight to search. Method and Asr stay automatic unless you press Change.")
     + row("".join(first), 29, "align-items:flex-start"))


# ---------------------------------------------------------------- settings
def setting(name, note, control):
    return row(col(t(name, 13.5, c["ink"], 600) + (t(note, 11.5, c["muted"]) if note else ""), 1, "flex:1") + control, 12, f'padding:9px 14px;background:{c["card"]};border:1px solid {c["line"]};border-radius:12px')


def select(value, w=170):
    return f'<button type="button" style="min-width:{w}px;min-height:32px;display:flex;align-items:center;justify-content:space-between;gap:8px;padding:0 10px;border:1px solid {c["line"]};border-radius:6px;background:{c["bg"]};color:{c["ink"]};font-size:12.5px">{value}{svg(I["chev"], 14, c["muted"])}</button>'


def seg(options, on):
    return row("".join(f'<button type="button" style="min-height:30px;padding:0 11px;border:1px solid {c["gold"] if o == on else c["line"]};border-radius:6px;background:{c["soft"] if o == on else c["bg"]};color:{c["ink"]};font-size:12px;font-weight:{700 if o == on else 400}">{o}</button>' for o in options), 4)


NAV = ["Location", "Calculation method", "Asr", "Alerts", "Ramadan", "Display", "General"]


def settings_window(active, title, body, h):
    nav = col("".join(f'<button type="button" style="min-height:34px;text-align:left;padding:0 12px;border:0;border-left:3px solid {c["gold"] if n == active else "transparent"};border-radius:4px;background:{c["soft"] if n == active else "transparent"};color:{c["ink"]};font-size:12.5px;font-weight:{700 if n == active else 400}">{n}</button>' for n in NAV), 2, "width:150px;flex:none")
    return win("MuslimSalat settings", row(nav + col(h2(title, c, 20) + body, 8, "flex:1;min-width:0"), 16, "align-items:stretch;flex:1"), 590, h, pad=14)


loc = (setting("Automatic", "Windows location. Move about 5 km or into another city and you get that place’s mosque.", switch(c, False))
       + row(svg(I["search"], 16, c["muted"]) + t("Search a city and press Enter", 13, c["muted"]), 8, f'padding:10px 12px;border:1px solid {c["line"]};border-radius:10px;background:{c["card"]}')
       + t("Saved places", 12, c["muted"], 700)
       + choice(c, "London, United Kingdom", "Times: Regent’s Park Mosque (London Central Mosque)", True) + choice(c, "Dubai, United Arab Emirates", "Times: IACAD Dubai · shown in Dubai time") + choice(c, "Springfield, MO, USA", "Times: ISNA (15°) · America/Chicago"))
method = (choice(c, "Automatic: my local mosque", "Recommended · Times: Regent’s Park Mosque (London Central Mosque)", True)
          + row(svg(I["search"], 16, c["muted"]) + t("Filter methods", 13, c["muted"]), 8, f'padding:8px 12px;border:1px solid {c["line"]};border-radius:10px;background:{c["card"]}')
          + choice(c, "ADAMS Center, Sterling VA (FCNA 15°)", "Verified · Fajr 15.2° · Isha 15°") + choice(c, "All Ceylon Jamiyyathul Ulama", "Verified · Fajr 20.1° · Isha 18.8°") + choice(c, "Birmingham Central Mosque", "Verified · Fajr 12.6° · Isha 14.5°")
          + t("Choosing one replaces your local mosque’s timetable. Automatic is always at the top.", 11.5, c["goldtext"], 700))
asr = (choice(c, "Automatic: as my local mosque", "Today 1:37 PM", True) + choice(c, "Standard", "Shafi’i, Maliki, Hanbali · replaces the mosque’s Asr") + choice(c, "Hanafi", "Today 2:08 PM · replaces the mosque’s Asr")
       + t("Times: Regent’s Park Mosque (London Central Mosque)", 11.5, c["muted"]))
alert_rows = "".join(row(t(n, 13, c["ink"], 600, "width:70px") + seg(["Adhan", "Chime", "Silent", "Off"], m), 10, "justify-content:space-between") for n, m in (("Fajr", "Adhan"), ("Sunrise", "Off"), ("Dhuhr", "Adhan"), ("Asr", "Adhan"), ("Maghrib", "Adhan"), ("Isha", "Chime")))
alert_rows = alert_rows.replace(">Adhan</button>", ">Adhan</button>")
sunrise_fix = row(t("Sunrise", 13, c["ink"], 600, "width:70px") + seg(["Silent", "Off"], "Off"), 10, "justify-content:space-between")
alert_rows = alert_rows.replace(row(t("Sunrise", 13, c["ink"], 600, "width:70px") + seg(["Adhan", "Chime", "Silent", "Off"], "Off"), 10, "justify-content:space-between"), sunrise_fix)
alerts = (col(row(t("Set all", 13, c["goldtext"], 700, "width:70px") + seg(["Adhan", "Chime", "Silent", "Off"], ""), 10, "justify-content:space-between") + alert_rows, 6, f'padding:10px 14px;background:{c["card"]};border:1px solid {c["line"]};border-radius:12px')
          + setting("Reminder before prayer", "", select("Off", 120))
          + setting("Adhan volume", "Separate from Windows volume", row(f'<div style="width:110px;height:4px;background:{c["line"]};border-radius:2px"><div style="width:70%;height:4px;background:{c["gold"]}"></div></div>' + btn("▶ Test", c), 10))
          + setting("Let the adhan break through Do not disturb", "Off: stay silent. Windows also asks you to allow it.", switch(c, False)))
ram = (setting("Suhoor reminder", "Chime before Imsak. Never an adhan.", select("30 minutes before", 150))
       + setting("Imsak alert", "Chime, where Imsak is earlier than Fajr", switch(c, True))
       + setting("Hijri date adjustment", "For local moon sighting · today: 26 Jumada al-Akhirah", seg(["−2", "−1", "0", "+1", "+2"], "0"))
       + t("Ramadan mode turns itself on and off. Iftar is the Maghrib alert, once.", 11.5, c["muted"]))
disp = (setting("Time format", "", seg(["12 h", "24 h"], "12 h")) + setting("Theme", "", seg(["System", "Light", "Dark"], "System"))
        + setting("Tray shows", "A tray icon holds two characters", select("Countdown", 150))
        + col(row(tray("45", "dark", 20) + t("Countdown: number icon, exact time in tooltip", 12, c["ink"]), 10)
              + row(pill("light", "Asr 1:37 PM", "1:12", 28) + t("Next name + time: uses the pill", 12, c["ink"]), 10)
              + row(tray("mark", "dark", 20) + t("Icon only", 12, c["ink"]), 10), 10, f'padding:12px 14px;border:1px dashed {c["line"]};border-radius:12px')
        + setting("Countdown pill", "Floats above the clock", switch(c, False)))
gen = (setting("Start with Windows", "You can also turn it off in Task Manager", switch(c, True))
       + setting("Keep notifications if I quit", "Windows shows them without the full adhan", switch(c, True))
       + setting("Language", "39 languages from the website", select("System (English)", 150))
       + setting("Version 1.0.0", "Up to date · checked today. Updates come from the Microsoft Store.", btn("Check now", c))
       + t("About", 12, c["muted"], 700)
       + setting("About and privacy", "No account, no ads. Your place is sent to muslimsalat.com only to fetch times.", t("Open ›", 12.5, c["goldtext"], 700))
       + setting("Support MuslimSalat", "Opens in your browser", btn("Donate", c, True)))

grid = "".join((settings_window("Location", "Location", loc, 560), settings_window("Calculation method", "Calculation method", method, 560),
                settings_window("Asr", "Asr", asr, 600), settings_window("Alerts", "Alerts", alerts, 600),
                settings_window("Ramadan", "Ramadan", ram, 500), settings_window("Display", "Display", disp, 500),
                settings_window("General", "General", gen, 580)))
note = col(label("One window, seven sections", "Same set and order as every MuslimSalat app. Opens from the gear or the tray menu; changes apply at once, no Save button.")
           + t("The window follows System / Light / Dark. Closing it leaves the app running in the tray.", 13, "#1F1D18"), 12, "width:590px;padding:24px 0")
page("Settings.dc.html", "Settings window, all sections", 1280, 2520,
     head("5 · Settings window", "Shown here once per section.")
     + f'<div style="display:grid;grid-template-columns:repeat(2,590px);gap:20px">{grid}{note}</div>')


# ---------------------------------------------------------------- search and qibla
def dial(size):
    layer = lambda src, extra="": f'<img src="{src}" alt="" style="position:absolute;left:0;top:0;width:100%;height:100%;{extra}">'
    return (f'<div role="img" aria-label="Qibla dial, needle at 119 degrees from north" style="position:relative;width:{size}px;height:{size}px;flex:none">'
            + layer(Q["throne"]) + layer(Q["body"]) + layer(Q["rete"]) + layer(Q["kaaba"], "transform:rotate(118.99deg)") + layer(Q["needle"], "transform:rotate(118.99deg)") + layer(Q["hub"]) + "</div>")


d = DARK
qibla = win("Qibla", row(svg(I["back"], 16, d["muted"]) + t("London, United Kingdom", 13, d["ink"], 700), 8)
            + dial(308)
            + col(f'<div style="font:600 40px/1.1 {SERIF};color:{d["ink"]}">119°</div>' + t("from true north, clockwise (east-south-east)", 13, d["muted"]) + t("4,794 km to Makkah", 14, d["goldtext"], 700), 4, "align-items:center;text-align:center")
            + t("This PC has no compass, so the dial keeps north at the top. Find north with your phone or a map, then turn 119° to the right. If Windows reports a compass sensor, the dial turns and says “turn left / right”.", 12, d["muted"], style="text-align:center"), 360, theme="dark", pad=18)


def results(title, field, body, h=300):
    return col(label(title) + win("Location", row(svg(I["search"], 16, c["muted"]) + t(field, 13.5, c["ink"]), 8, f'padding:10px 12px;border:1px solid {c["goldline"]};border-radius:10px;background:{c["card"]}') + body, 380, h, pad=16), 10)


search_col = col(
    results("Found: confirm it", "springfield", choice(c, "Springfield, MO, USA", "Times: ISNA / Fiqh Council of North America (15°)", True)
            + t("Not this one? Add the state or country: “springfield il”.", 12, c["muted"]) + row(btn("Use this place", c, True) + btn("Save to list", c), 8), 310)
    + results("Not found", "zzzzqqq", col(row(svg(I["warn"], 18, "#9A4A14") + t("We could not find that place.", 13.5, c["ink"], 700), 8) + t("Try another spelling, or add the country.", 12.5, c["muted"]), 6), 170)
    + results("Location permission refused", "Search for your city", col(t("Windows location is off for this app. Searching works just as well.", 12.5, c["ink"]) + row(btn("Open Windows location settings", c), 0), 8), 225), 20)

page("QiblaSearch.dc.html", "Qibla and location search", 1280, 1060,
     head("6 · Qibla and location search", "The website’s brass astrolabe dial. Search sends the text to the API, which returns one best match with city, state and country to confirm.")
     + row(col(label("Qibla window (from the flyout or menu)") + qibla, 10) + search_col, 80, "align-items:flex-start"))


# ---------------------------------------------------------------- states
def banner(cc, icon, title, body, tone):
    bg, line = (cc["soft"], cc["goldline"]) if tone == "gold" else ("#FDECE2", "#E9A782")
    return row(svg(I[icon], 18, "#9A4A14" if tone != "gold" else cc["goldtext"]) + col(t(title, 12.5, "#1F1D18" if tone != "gold" else cc["ink"], 700) + t(body, 11.5, "#4C4038" if tone != "gold" else cc["muted"]), 0), 10, f'padding:9px 12px;border-radius:10px;background:{bg};border:1px solid {line}')


rows_off = prow(c, "Dhuhr", "11:57 AM", "now") + prow(c, "Asr", "1:37 PM", "next") + prow(c, "Maghrib", "3:55 PM") + prow(c, "Isha", "5:33 PM", "", "chime")
offline = flyout("light", banner(c, "cloudoff", "Offline", "Using times saved on 1 December. Alerts still work until 31 December.", "gold") + hero(c, "Next prayer", "Asr", "1:37 PM", "1:12:04", 28, "Sunday 6 December") + col(rows_off, 2))
stale = flyout("light", banner(c, "warn", "No times saved for this month", "Connect to the internet once. Alerts are paused until then.", "red")
               + f'<div style="padding:40px 16px;border:1px dashed {c["line"]};border-radius:16px;display:flex;flex-direction:column;gap:12px;align-items:center;text-align:center">{svg(I["cloudoff"], 36, c["muted"])}{t("We never guess prayer times.", 14, c["ink"], 700)}{btn("Try again", c, True)}</div>')
loading = flyout("dark", f'<div style="height:130px;border-radius:16px;background:{DARK["card"]};display:flex;align-items:center;justify-content:center">{t("Fetching times for London…", 13, DARK["muted"])}</div>'
                 + col("".join(f'<div style="height:32px;border-radius:10px;background:{DARK["card"]};opacity:{o}"></div>' for o in (1, .85, .7, .55, .4)), 6))
server = flyout("dark", banner(LIGHT, "warn", "Could not update", "The server did not answer. Saved times are in use; the app will try again.", "red")
                + hero(DARK, "Next prayer", "Asr", "1:37 PM", "1:12:04", 28, "Last updated 1 December"))
page("States.dc.html", "Offline, error and loading states", 1600, 760,
     head("7 · Offline and error states", "Times are fetched a month at a time (the next month near its end, Ramadan when it is near). Nothing at prayer time needs the network.")
     + row(col(label("Offline, cache good") + offline, 10) + col(label("Offline, nothing cached", "Tray icon gets an orange mark.") + row(tray("alert", "light", 32), 0) + stale, 10)
           + col(label("First fetch / new place") + loading, 10) + col(label("Server error") + server, 10), 26, "align-items:flex-start"))


# ---------------------------------------------------------------- plan
def card(title, body, extra=""):
    return f'<div style="background:#fff;border:1px solid #E7E2D6;border-radius:16px;padding:20px;display:flex;flex-direction:column;gap:10px;{extra}"><h2 style="margin:0;font:600 19px/1.3 {SERIF}">{title}</h2>{body}</div>'


def ul(items):
    return '<ul style="margin:0;padding-left:18px;font-size:13px;line-height:1.65">' + "".join(f"<li>{i}</li>" for i in items) + "</ul>"


def table(headers, rows_, widths):
    cell = lambda v, w, b=False: f'<div style="padding:7px 10px;font-size:12.5px;line-height:1.45;border-top:1px solid #E7E2D6;font-weight:{700 if b else 400}">{v}</div>'
    out = "".join(cell(h, 0, True) for h in headers)
    for r in rows_:
        out += cell(r[0], 0, True) + cell(r[1], 0) + cell(r[2], 0)
    return f'<div style="display:grid;grid-template-columns:{widths}">{out}</div>'


features = ul(["Tray icon: countdown, or icon only; tooltip; optional countdown pill; right-click menu",
               "Flyout: today’s times, countdown, Hijri date, per-prayer alert button, pause sounds, Qibla",
               "Adhan (bundled, 3 min 20 s after trimming the 9 s of silence it starts with), chime, silent notification or off, per prayer; volume; Stop everywhere",
               "Ramadan mode by itself: banner, day count, Suhoor reminder, Imsak, Iftar = Maghrib (once)",
               "Sleep, restart, clock and time-zone safe: never an adhan more than 2 minutes late",
               "Respects Do not disturb and Focus; optional break-through, off by default",
               "Works offline from a month-ahead cache; times shown in the chosen place’s zone",
               "Location from Windows (with permission) or city search; saved places",
               "First run in three steps; settings window; light, dark or system; 12/24 h; start with Windows",
               "Backup notifications if the app is quit (to be proven on Windows)",
               "Your local mosque’s timetable by default, named on the flyout and in settings; method or Asr replace it only if you pick one",
               "New method or timetable on the server reaches the app silently; new app versions are offered from the Microsoft Store",
               "Donate button in Settings › About only: opens the donate page in the browser; no payment in the app",
               "English first; other languages reuse the website’s strings where they fit"])

stack = table(["", "Tauri 2 (Rust + web UI) — recommended", "WinUI 3 / .NET"],
              [("Build from this Mac", "Core and UI build and test here. Windows build, MSIX and Windows-only code need Windows.", "WinUI cannot be built on macOS. Only a plain .NET logic library could be tested here (.NET is not installed)."),
               ("Check the design here", "Same HTML screens run in a browser for screenshots.", "Every screen needs Windows."),
               ("Windows features", "Toasts, location, notification mode, power events through Microsoft’s Rust “windows” crate.", "Native and first-class."),
               ("Tray", "Built in.", "Needs a third-party library."),
               ("Store (MSIX)", "Tauri makes MSI/EXE only; we add a manifest and pack the MSIX on Windows. The Store signs it.", "MSIX is the standard output."),
               ("Memory in background", "Web views are closed when hidden; only the small Rust process stays (to be measured).", ".NET runtime stays loaded."),
               ("Later", "Linux from the same code.", "Windows only."),
               ("Look", "Drawn to match Windows 11; not native controls.", "Native Fluent controls.")], "150px minmax(0,1fr) minmax(0,1fr)")

testing = ul(["<b>On this Mac:</b> unit tests (times and zones, scheduling, resume catch-up, Ramadan, Iftar de-duplication), UI screenshots in a browser",
              "<b>Cross-build from this Mac:</b> compiling the Windows program here should be possible; not yet tried",
              "<b>A real Windows PC or VM (required):</b> tray at several scales, toasts and Stop, audio, sleep/resume, Do not disturb, location, MSIX packaging, install and Store update. No GitHub Actions, as you asked",
              "This Mac has 15 GB free: too little for a Windows VM unless space is freed or an external drive is used"])

limits = ul(["A tray icon cannot show text: two characters at most, hence hours/minutes icon plus tooltip and pill",
             "Windows hides new tray icons behind ^ until you drag them out",
             "A sleeping or switched-off PC cannot call the adhan; you get a notice on wake",
             "Reading Do not disturb is documented only for recent Windows 11; on older versions behaviour must be tested",
             "PCs have no vibration; most have no compass"])

decide = ul(["Approve the design, or tell me what to change",
             "Which Windows PC or VM can I use? (Windows 11? Windows 10?)",
             "OK to use Tauri 2?",
             "Tray default: countdown number (proposed) or icon only",
             "Imsak: API gives Imsak = Fajr in many countries; proposed: one row and alert there (a note for the shared spec)",
             "Is the identifier com.muslimsalat.app, and which Partner Center account and app name?",
             "Do you have a Fajr adhan recording?"])

page("Plan.dc.html", "Features, stack and decisions", 1280, 1480,
     head("8 · Features, stack and what I need from you", "Nothing is built yet. App code starts after your approval.")
     + f'<div style="display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:16px">'
     + card("Features", features) + card("Decisions for you", decide, "border-color:#B8860B;background:#FBF3DE")
     + card("Stack", stack, "grid-column:1 / -1") + card("How it gets tested", testing) + card("Honest limits", limits) + "</div>")

# ---------------------------------------------------------------- updates
def close_btn(cc):
    return f'<button type="button" aria-label="Dismiss" style="width:28px;height:28px;flex:none;display:flex;align-items:center;justify-content:center;border:0;border-radius:6px;background:transparent">{svg(I["close"], 13, cc["muted"])}</button>'


def notebar(cc, icon, title, body, actions="", tone="gold", dismiss=True):
    bg, line = {"gold": (cc["soft"], cc["goldline"]), "plain": (cc["card"], cc["line"]), "strong": (cc["soft"], cc["gold"])}[tone]
    top = row(svg(I[icon], 18, cc["goldtext"]) + col(t(title, 13, cc["ink"], 700) + t(body, 12, cc["muted"]), 1, "flex:1") + (close_btn(cc) if dismiss else ""), 10, "align-items:flex-start")
    return f'<div style="display:flex;flex-direction:column;gap:8px;padding:10px 10px 10px 12px;border-radius:12px;background:{bg};border:{2 if tone == "strong" else 1}px solid {line}">{top}{actions}</div>'


def today(theme, bar):
    cc = DARK if theme == "dark" else LIGHT
    rows_ = prow(cc, "Dhuhr", "11:57 AM", "now") + prow(cc, "Asr", "1:37 PM", "next") + prow(cc, "Maghrib", "3:55 PM") + prow(cc, "Isha", "5:33 PM", "", "chime")
    return flyout(theme, bar + hero(cc, "Next prayer", "Asr", "1:37 PM", "1:12:04", 28, "Sunday 6 December · 26 Jumada al-Akhirah 1448") + col(rows_, 2))


available = today("light", notebar(LIGHT, "down", "Update available · 1.1.0", "Example message from the server.", row(btn("Update", LIGHT, True), 8, "padding-left:28px")))
please = today("light", notebar(LIGHT, "warn", "Please update", "This version has a problem that is fixed in a newer one. Your times and alerts keep working.", btn("Update now", LIGHT, True), "strong", False))
notice = today("dark", notebar(DARK, "info", "Notice", "Example notice text sent by MuslimSalat.", row(t("Learn more ›", 12.5, DARK["goldtext"], 700), 0, "padding-left:28px"), "plain"))
progress = (f'<div style="padding-left:28px;display:flex;flex-direction:column;gap:4px"><div style="height:4px;border-radius:2px;background:{LIGHT["line"]}"><div style="width:40%;height:4px;border-radius:2px;background:{LIGHT["gold"]}"></div></div>' + t("40% · the app restarts itself", 11.5, LIGHT["muted"]) + "</div>")
installing = today("light", notebar(LIGHT, "down", "Installing update", "From the Microsoft Store. Windows asks you to confirm first.", progress, "gold", False))

versions = col(
    label("Settings › General")
    + row(col(t("Version 1.0.0", 13.5, LIGHT["ink"], 600) + t("Up to date · checked today", 11.5, LIGHT["muted"]), 1, "flex:1") + btn("Check now", LIGHT), 12, f'padding:9px 14px;background:#fff;border:1px solid {LIGHT["line"]};border-radius:12px')
    + row(col(t("Version 1.0.0", 13.5, LIGHT["ink"], 600) + t("1.1.0 is available", 11.5, LIGHT["goldtext"]), 1, "flex:1") + btn("Update", LIGHT, True), 12, f'padding:9px 14px;background:#fff;border:1px solid {LIGHT["goldline"]};border-radius:12px'), 10, "width:420px")

rules = col(label("How it behaves") + ul([
    "Checked at launch, after sleep and once a day. If the check fails, nothing happens",
    "<b>New data</b> (a method or timetable changed): no screen at all. The app refetches and reschedules; old times stay until the new ones arrive",
    "<b>Update available:</b> a row in the flyout only, no pop-up; once dismissed, not shown again for that version",
    "<b>Please update:</b> stays on every launch; never blocks times or alerts",
    "<b>Notice:</b> shown once",
    "One banner at a time: please update, then offline or error, then notice, then update. None while the adhan plays",
    "Installing never starts during an adhan or just before a prayer. If installing here fails, the button opens the Store page"]), 8, "width:900px")

page("Updates.dc.html", "Updates and notices", 1600, 1100,
     head("9 · Updates and notices", "The Microsoft Store does the updating; the app only asks. No self-updater in the Store build. Banner texts marked as examples come from the server.")
     + row(col(label("Update available", "Dismissible, once per version.") + available, 10) + col(label("Please update", "Below the minimum version. No close button.") + please, 10)
           + col(label("Notice", "Once per notice.") + notice, 10) + col(label("Installing", "After pressing Update.") + installing, 10), 26, "align-items:flex-start")
     + row(versions + rules, 60, "align-items:flex-start"))


boards = [("Main.dc.html", 0, 0, 1280, 960, "1 Tray"), ("Flyout.dc.html", 1360, 0, 1280, 1260, "2 Flyout"), ("Toasts.dc.html", 2720, 0, 1280, 960, "3 Notifications"),
          ("FirstRun.dc.html", 0, 1400, 1280, 720, "4 First run"), ("Settings.dc.html", 1360, 1400, 1280, 2520, "5 Settings"), ("QiblaSearch.dc.html", 2720, 1400, 1280, 1060, "6 Qibla and search"),
          ("States.dc.html", 0, 4040, 1600, 760, "7 Offline and errors"), ("Plan.dc.html", 1680, 4040, 1280, 1480, "8 Features and stack"), ("Updates.dc.html", 0, 4920, 1600, 1100, "9 Updates")]
json.dump({"v": 3, "createdOnFiles": {"v": 1, "at": "2026-12-06T00:00:00Z"}, "title": "MuslimSalat for Windows — design",
           "launch": {"view": "canvas"}, "pages": [], "boards": {b[0]: {"x": b[1], "y": b[2], "w": b[3], "h": b[4], "title": b[5]} for b in boards},
           "order": [b[0] for b in boards], "notes": {}, "designSystems": []}, open(os.path.join(OUT, "canvas.json"), "w"), indent=1)
for b in boards:
    print(b[0], os.path.getsize(os.path.join(OUT, b[0])))
