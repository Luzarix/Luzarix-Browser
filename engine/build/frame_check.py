"""The window a page sees around itself on screens of several scales (WU-B4-01): `outerWidth` / `innerWidth` and their
heights, the screen, the pointer's `screenX` against its `clientX`.

Pass: the screen is the model's to the pixel; a maximised window fills the available area and has no frame at its
sides, a normal one has the frame real Chrome has at that scale (`FRAMES`, Chrome for Testing 159 on Windows 11 with
`--force-device-scale-factor`); fullscreen covers the whole screen and gives the maximised window back. The outer size
of a window that was maximised is smaller there by the frame it does not have, as Chrome has it.

Usage: python engine/build/frame_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import math
import sys
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b401"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>frame</title><style>body{margin:0;height:100vh}</style><script>
let click = null;
addEventListener("click", (e) => {
  click = [e.screenX - e.clientX - screenX, e.screenY - e.clientY - screenY];
  if (!document.fullscreenElement) document.documentElement.requestFullscreen();
});
const read = () => ({outer: [outerWidth, outerHeight], inner: [innerWidth, innerHeight], at: [screenX, screenY],
                     screen: [screen.width, screen.height], avail: [screen.availWidth, screen.availHeight],
                     dpr: devicePixelRatio, fullscreen: !!document.fullscreenElement, click});
const settled = (wanted) => new Promise((done) => {
  const end = performance.now() + 5000;
  let calm = 0, last = "";
  const look = () => {
    const now = JSON.stringify(read());
    calm = now === last && !!document.fullscreenElement === wanted ? calm + 1 : 0;
    last = now;
    if (calm >= 5 || performance.now() > end) done(read()); else setTimeout(look, 100);
  };
  look();
});
onload = () => fetch("/ready", {method: "POST", body: "{}"});
</script><body></body>"""
TASKBAR = 48
# Screens of real computers: CSS size and scale.
SCREENS = [(1920, 1080, 1), (1536, 864, 1.25), (1707, 960, 1.5), (1280, 800, 2)]
WINDOW = {"width": 900, "height": 500, "x": 20, "y": 10, "frame": "windows-11"}
# Scale -> outer size of `WINDOW` and what its frame, tabs and toolbar take of it, in Chrome.
FRAMES = {1: ([900, 500], [16, 95]), 1.25: ([900, 502], [14, 95]), 1.5: ([900, 500], [14, 94]),
          2: ([900, 500], [13, 93])}
# Scale -> pixels of a sizeable frame (SM_CXSIZEFRAME + SM_CXPADDEDBORDER of that DPI in Windows 11).
FRAME_PIXELS = {1: 8, 1.25: 9, 1.5: 11, 2: 13}
# Tabs and toolbar of a maximised window: 87 at 100 %, the rounding of a scale around it.
BARS = range(86, 89)


def model_of(width: int, height: int, scale: float, window: dict | None) -> dict:
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    avail = height - TASKBAR
    model["device"]["screens"] = [{"width": width, "height": height, "avail_width": width, "avail_height": avail,
                                   "dpr": scale, "color_depth": 24, "refresh_hz": 60}]
    model["device"]["window"] = window or {"frame": "windows-11", "maximized": True, "width": width, "height": avail}
    return model


def look(exe: Path, route: Route, model: dict, fullscreen: bool) -> dict:
    """What the page reads, and with `fullscreen` what it reads there and afterwards."""
    site = Pages({"/": PAGE})
    work = work_folder("lb-frame-")
    host = Host(exe, work / "host", route=route)
    try:
        host.start()
        host.open(PROFILE, model, work / "user-data", [site.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")

        def settled(wanted: bool) -> dict:
            ask = {"profile": PROFILE, "page": page, "expression": f"settled({json.dumps(wanted)})", "world": "main"}
            return host.call("script.evaluate", ask, timeout=30)["value"]

        seen = {"window": settled(False)}
        if fullscreen:
            click = {"action": "click", "x": 200, "y": 200, "button": "left", "click_count": 1}
            host.call("input.mouse", {"profile": PROFILE, "page": page, "event": click})
            seen["fullscreen"] = settled(True)
            host.call("script.evaluate", {"profile": PROFILE, "page": page, "expression": "document.exitFullscreen()",
                                          "world": "main"})
            seen["after"] = settled(False)
        return seen
    finally:
        host.stop()
        site.close()


def fullscreen_window(size: tuple) -> tuple[list[int], list[int]]:
    """Place and outer size of a window that went fullscreen from maximised: Chromium (`ScreenWin::ScreenToDIPRect`)
    rounds the place to the nearest pixel and the size outwards."""
    width, height, scale = size
    frame = FRAME_PIXELS[scale]
    at, left = math.floor(frame / scale + 0.5), math.floor(frame / scale)
    return [at, at], [math.ceil((math.floor(side * scale) - frame) / scale) - left for side in (width, height)]


def maximised_failures(size: tuple, seen: dict) -> list[str]:
    width, height, scale = size
    window, full, after = seen["window"], seen["fullscreen"], seen["after"]
    avail = [width, height - TASKBAR]
    bars = window["outer"][1] - window["inner"][1]
    checks = {
        "the screen": window["screen"] == [width, height] and window["avail"] == avail and window["dpr"] == scale,
        "the window fills the available area": window["outer"] == avail and window["at"] == [0, 0],
        "no frame at the sides": window["inner"][0] == width,
        "tabs and toolbar": bars == 87 if scale == 1 else bars in BARS,
        "the pointer": after["click"] is not None and after["click"][0] == 0 and abs(after["click"][1] - bars) <= 1,
        "fullscreen covers the screen": full["fullscreen"] and full["inner"] == [width, height],
        "the outer size in fullscreen": (full["at"], full["outer"]) == fullscreen_window(size),
        "maximised again": [after["outer"], after["inner"]] == [window["outer"], window["inner"]],
    }
    return [f"{width}x{height}@{scale}: {name}" for name, passed in checks.items() if not passed]


def window_failures(size: tuple, seen: dict) -> list[str]:
    window = seen["window"]
    frame = [window["outer"][axis] - window["inner"][axis] for axis in (0, 1)]
    same = (window["outer"], frame, window["at"]) == (*FRAMES[size[2]], [WINDOW["x"], WINDOW["y"]])
    return [] if same else [f"{size[0]}x{size[1]}@{size[2]}: a normal window, frame {frame}"]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    exe = args.exe or common.dev_exe()
    route = Route()
    problems, seen = [], {}
    try:
        for size in SCREENS:
            maximised = look(exe, route, model_of(*size, None), True)
            normal = look(exe, route, model_of(*size, WINDOW), False)
            seen[f"{size[0]}x{size[1]}@{size[2]}"] = {"maximised": maximised, "normal": normal}
            problems += maximised_failures(size, maximised) + window_failures(size, normal)
    finally:
        route.close()
    (args.out / "frame.json").write_text(json.dumps({"failures": problems, "seen": seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
