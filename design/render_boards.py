#!/usr/bin/env python3
"""Renders the design boards to docs/design/*.png with headless Chrome.

    python3 design/gen_mockups.py && python3 design/render_boards.py

CHROME_PATH points elsewhere if Chrome is not in /Applications."""
import json, os, re, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
CANVAS = os.path.join(HERE, "canvas", "project")
OUT = os.path.join(HERE, "..", "docs", "design")
CHROME = os.environ.get("CHROME_PATH", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
BLOBS = {"902158c233663931afc6b691d0032dc9": "logo.png", "aadbd13bf2803a8701cf78a246c84f17": "body.webp",
         "71de20a0378788c341019600482add66": "rete.webp", "13f7dc4b7ed759586ee1dfcafc787a9a": "throne.webp",
         "84f568e1d49e77a3c68e7f60b5407997": "kaaba.webp", "a530eabdadf7ce872c74663aad69c4e6": "needle.webp",
         "8e34685bcfef522856028839e1fbaf9f": "hub.webp"}
# After the page loads, list any element whose content is wider or taller than its box.
CHECK = """<script>addEventListener('load',()=>document.fonts.ready.then(()=>{const bad=[];const root=document.body.firstElementChild;
const need=[...root.children].reduce((m,e)=>Math.max(m,e.getBoundingClientRect().bottom),0);
const right=[...root.querySelectorAll('*')].reduce((m,e)=>Math.max(m,e.getBoundingClientRect().right),0);
for(const e of root.querySelectorAll('div,button')){if(!e.clientWidth)continue;if(e.scrollHeight>e.clientHeight+2||e.scrollWidth>e.clientWidth+2){
const s=getComputedStyle(e);if(s.display!=='inline')bad.push((e.textContent||'').trim().slice(0,40)+' ['+e.clientWidth+'x'+e.clientHeight+' needs '+e.scrollWidth+'x'+e.scrollHeight+']')}}
document.title=JSON.stringify({bottom:Math.round(need),right:Math.round(right),bad:bad.slice(0,12)})}))</script>"""


def standalone(src, w, h):
    inner = src.split("<x-dc>", 1)[1].rsplit("</x-dc>", 1)[0]
    helmet = re.search(r"<helmet>(.*?)</helmet>", inner, re.S).group(1)
    body = re.sub(r"<helmet>.*?</helmet>", "", inner, flags=re.S).strip()
    for blob, name in BLOBS.items():
        body = body.replace("/_blob/" + blob, "file://" + os.path.join(HERE, "assets", name))
    return f'<!doctype html><html lang="en"><head><meta charset="utf-8">{helmet}</head><body style="width:{w}px">{body}{CHECK}</body></html>'


def chrome(profile, *args):
    return subprocess.run([CHROME, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
                           f"--user-data-dir={profile}", "--force-device-scale-factor=1", "--virtual-time-budget=15000",
                           "--allow-file-access-from-files", *args], capture_output=True, text=True, timeout=120)


def main():
    index = json.load(open(os.path.join(CANVAS, "canvas.json")))
    os.makedirs(OUT, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        for number, name in enumerate(index["order"], 1):
            board = index["boards"][name]
            w, h = board["w"], board["h"]
            page = os.path.join(tmp, "board.html")
            open(page, "w").write(standalone(open(os.path.join(CANVAS, name)).read(), w, h))
            stem = f"{number:02d}-{name.split('.')[0].lower()}"
            png = os.path.join(OUT, stem + ".png")
            chrome(os.path.join(tmp, "p"), f"--window-size={w},{h}", f"--screenshot={png}", "file://" + page)
            dom = chrome(os.path.join(tmp, "p"), f"--window-size={w},{h}", "--dump-dom", "file://" + page).stdout
            found = re.search(r"<title>(.*?)</title>", dom, re.S)
            print(stem, f"{w}x{h}", found.group(1) if found else "no check result")


if __name__ == "__main__":
    sys.exit(main())
