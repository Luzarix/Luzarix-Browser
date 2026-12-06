"""Frames of an offscreen page through a frame ring (spike A-02): the engine's development driver captures the shown
page into a ring (`{"frames": <ring>}`), the service's reader (`lb-frames` example `ring_probe`) reads it while the
page animates and again after it stops, reporting frame rate, delivery latency and the last picture.

Usage: python engine/build/frame_ring_check.py --out <folder> [--exe <chrome.exe>] [--fps 60] [--refresh-rate 60]
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
import uuid
from pathlib import Path

import common
from engine_session import Pages, Session

REPO = common.ENGINE.parent
# A box moves every animation frame for ANIMATE_MS, then the page stands still.
ANIMATE_MS = 7000
PAGE = ("""<!doctype html><meta charset="utf-8"><title>frames</title>
<style>body{margin:0;background:#202830;font:24px Arial;color:#fff}#b{position:absolute;top:120px;width:80px;
height:80px;background:#e85}</style><p>Luzarix frame ring</p><div id="b"></div><script>
const box = document.getElementById("b"), start = performance.now();
const tick = (now) => { box.style.left = (40 + (now - start) / 4 % 900) + "px";
  if (now - start < ANIMATE_MS) requestAnimationFrame(tick); };
requestAnimationFrame(tick);
</script>""").replace("ANIMATE_MS", str(ANIMATE_MS)).encode()


def probe(ring: str, seconds: int, picture: Path | None) -> dict:
    command = ["cargo", "run", "-q", "-p", "lb-frames", "--example", "ring_probe", "--", ring, str(seconds)]
    if picture:
        command.append(str(picture))
    out = subprocess.run(command, cwd=REPO / "service", capture_output=True, text=True).stdout.strip()
    return json.loads(out.splitlines()[-1]) if out else {"error": "no output"}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--fps", type=int, default=60)
    parser.add_argument("--refresh-rate", type=int, default=60)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    # Build the reader first, so its compile time does not eat the measured window.
    subprocess.run(["cargo", "build", "-q", "-p", "lb-frames", "--example", "ring_probe"], cwd=REPO / "service",
                   check=True)
    ring = f"Local\\luzarix-browser-frames-check-{uuid.uuid4().hex[:8]}"
    steps = args.out / "actions.json"
    steps.write_text(json.dumps([{"wait_ms": 1000}, {"frames": ring, "fps": args.fps}]), encoding="utf-8")
    pages = Pages({"/": PAGE})
    session = Session(args.exe, ["--luzarix-window=offscreen", "--window-size=1280,800",
                                 "--screen-info={0,0 1920x1080 workAreaBottom=48}",
                                 f"--luzarix-refresh-rate={args.refresh_rate}", f"--luzarix-dev-actions={steps}"])
    try:
        started = time.monotonic()
        session.start(pages.url("/"))
        moving = probe(ring, 4, args.out / "moving.bmp")
        # Past the animation's end (it started about a second after launch).
        time.sleep(max(0.0, started + ANIMATE_MS / 1000 + 2.5 - time.monotonic()))
        still = probe(ring, 3, args.out / "still.bmp")
    finally:
        session.stop()
        pages.close()
    result = {"ring": ring, "fps_limit": args.fps, "refresh_rate": args.refresh_rate, "animating": moving,
              "still": still}
    (args.out / "frames.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if moving.get("frames") and still.get("frames", 1) <= 2 else 1


if __name__ == "__main__":
    sys.exit(main())
