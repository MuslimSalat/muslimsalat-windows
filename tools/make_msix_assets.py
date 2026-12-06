#!/usr/bin/env python3
"""Makes the package's icons and tiles from the website's brand icon, using ffmpeg."""
import os, subprocess, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
SOURCE = os.path.join(ROOT, "src-tauri", "icons", "icon.png")
OUT = os.path.join(ROOT, "packaging", "Assets")
NAVY = "0x10172E"


def make(name, width, height, share=1.0):
    side = max(1, round(min(width, height) * share))
    steps = f"scale={side}:{side}:flags=lanczos,pad={width}:{height}:(ow-iw)/2:(oh-ih)/2:color={NAVY},format=rgba"
    subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-i", SOURCE, "-vf", steps, "-frames:v", "1", os.path.join(OUT, name)], check=True)


def main():
    os.makedirs(OUT, exist_ok=True)
    for scale in (100, 200):
        k = scale // 100
        make(f"Square44x44Logo.scale-{scale}.png", 44 * k, 44 * k)
        make(f"Square150x150Logo.scale-{scale}.png", 150 * k, 150 * k)
        make(f"Wide310x150Logo.scale-{scale}.png", 310 * k, 150 * k)
        make(f"StoreLogo.scale-{scale}.png", 50 * k, 50 * k)
    for size in (16, 24, 32, 48, 256):
        make(f"Square44x44Logo.targetsize-{size}.png", size, size)
        make(f"Square44x44Logo.targetsize-{size}_altform-unplated.png", size, size)


if __name__ == "__main__":
    sys.exit(main())
