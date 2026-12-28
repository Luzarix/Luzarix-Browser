"""The screen of a profile whose windows are on the desktop (docs/reference/surfaces.md row 4, ADR 0022): pages are told of the
model's screen, whatever the monitor is, and the window keeps to it.

Pass, for a model with a screen smaller than the monitor, with the monitor at 125 and 150 % and with a larger screen:
every value a page reads of the screen is the model's; a maximised window is as large as the model's available area, or
as the monitor's where that has less room; the page's own height leaves the browser as much room as at the smaller
screen; in fullscreen the page is as large as the screen, and the window less the frame that Chrome takes off a
maximised one there, too, though it has none.

Usage: python engine/build/visible_screen_check.py --out <folder> [--exe <chrome.exe>]
The windows appear on the caller's desktop: here run it on a hidden one.
"""

from __future__ import annotations

import argparse
import copy
import ctypes
import json
import math
import sys
import time
from ctypes import wintypes
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from visible_window import VisibleChrome
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b408"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>screen</title>
<script>fetch("/report", {method: "POST", body: "{}"});</script>"""
TASKBAR = 48
SPI_GETWORKAREA = 0x30
SM_CXSIZEFRAME, SM_CXPADDEDBORDER = 32, 92
READ = """(() => {
  const matches = (feature, value) => matchMedia(`(${feature}: ${value}px)`).matches;
  return {
    screen: [screen.width, screen.height, screen.availWidth, screen.availHeight, screen.availLeft, screen.availTop,
             devicePixelRatio, screen.isExtended, screen.orientation.type],
    device: matches("device-width", screen.width) && matches("device-height", screen.height),
    outer: [outerWidth, outerHeight], at: [screenX, screenY], inner: [innerWidth, innerHeight]};
})()"""


def monitor() -> tuple[int, int, int, int]:
    """The primary monitor and its work area in physical pixels."""
    user32 = ctypes.windll.user32
    user32.SetProcessDpiAwarenessContext(ctypes.c_void_p(-4))
    work = wintypes.RECT()
    user32.SystemParametersInfoW(SPI_GETWORKAREA, 0, ctypes.byref(work), 0)
    return (user32.GetSystemMetrics(0), user32.GetSystemMetrics(1), work.right - work.left, work.bottom - work.top)


def screen_of(width: int, height: int, dpr: float) -> dict:
    return {"width": width, "height": height, "avail_width": width, "avail_height": height - TASKBAR, "dpr": dpr,
            "color_depth": 24, "refresh_hz": 60, "gamut": "srgb"}


def cases(width: int, height: int) -> dict[str, dict]:
    """The models' screens for a monitor of this size."""
    at = {f"at {round(dpr * 100)} %": screen_of(math.ceil(width / dpr), math.ceil(height / dpr), dpr)
          for dpr in (1.25, 1.5)}
    return {"smaller": screen_of(width * 3 // 4, height * 3 // 4, 1), **at,
            "larger": screen_of(width * 4 // 3, height * 4 // 3, 1)}


def seen_by_a_page(exe: Path, route: Route, screen: dict) -> dict:
    model = copy.deepcopy(json.loads(MODEL.read_text(encoding="utf-8")))
    model["device"]["screens"] = [screen]
    model["device"]["window"] = {"width": screen["avail_width"], "height": screen["avail_height"], "x": 0, "y": 0,
                                 "frame": "windows-10", "maximized": True}
    pages = Pages({"/": PAGE})
    args = ["--luzarix-window=visible", f"--force-device-scale-factor={screen['dpr']}"]
    host = Host(exe, work_folder("lb-visible-screen-"), args=args, route=route)
    try:
        host.start()
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False,
                  settings={"window_mode": "visible"})
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not pages.wait(1, 30):
            raise SystemExit("the page did not load")

        def read() -> dict:
            time.sleep(1.5)
            return host.call("script.evaluate", {"profile": PROFILE, "page": page, "expression": READ,
                                                 "world": "main"})["value"]
        maximised = read()
        VisibleChrome({host.hello["pid"]}).key("F11")
        return {**maximised, "fullscreen": read()}
    finally:
        host.stop()
        pages.close()


def frame_at(scale: float) -> int:
    """The frame of a window in physical pixels on a monitor with this scale."""
    metric, dpi = ctypes.windll.user32.GetSystemMetricsForDpi, round(96 * scale)
    return metric(SM_CXSIZEFRAME, dpi) + metric(SM_CXPADDEDBORDER, dpi)


def near(size: list[int], wanted: list[float]) -> bool:
    """`size` in whole CSS pixels is `wanted`, up to the rounding where that has a fraction."""
    return all(abs(got - want) < 1 if want % 1 else got == want for got, want in zip(size, wanted, strict=True))


def failures(seen: dict[str, dict], screens: dict[str, dict], size: list[int], work: list[int]) -> list[str]:
    """What is wrong, by the name of the case."""
    found = []
    chrome = seen["smaller"]["outer"][1] - seen["smaller"]["inner"][1]
    for name, got in seen.items():
        screen = screens[name]
        told = [screen["width"], screen["height"], screen["avail_width"], screen["avail_height"], 0, 0, screen["dpr"],
                False, "landscape-primary"]
        largest = [min(screen["avail_width"], work[0] / screen["dpr"]),
                   min(screen["avail_height"], work[1] / screen["dpr"])]
        whole = [min(screen["width"], size[0] / screen["dpr"]), min(screen["height"], size[1] / screen["dpr"])]
        frame = frame_at(screen["dpr"])
        corner = math.floor(frame / screen["dpr"])
        framed = [math.ceil(side - frame / screen["dpr"]) - corner for side in whole]
        full = got["fullscreen"]
        checks = {"the screen is the model's": got["screen"] == told, "device-width and device-height": got["device"],
                  "the window fills what the model's screen and the monitor hold": near(got["outer"], largest),
                  "the window is at the screen's corner": got["at"] == [0, 0],
                  "the page is as wide as the window": near(got["inner"][:1], largest[:1]),
                  "the screen is the same in fullscreen": full["screen"] == told,
                  "a page in fullscreen fills the screen": near(full["inner"], whole),
                  "a window in fullscreen is told of as by Chrome":
                      (full["at"], full["outer"]) == ([corner] * 2, framed),
                  # A pixel for the rounding at another scale.
                  "the browser keeps its height": abs(got["outer"][1] - got["inner"][1] - chrome) <= 1}
        found += [f"{name}: {check}" for check, passed in checks.items() if not passed]
    return found


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    width, height, *work = monitor()
    screens = cases(width, height)
    route = Route()
    try:
        seen = {name: seen_by_a_page(args.exe or common.dev_exe(), route, screen) for name, screen in screens.items()}
    finally:
        route.close()
    problems = failures(seen, screens, [width, height], work)
    report = {"failures": problems, "monitor": [width, height, *work], "screens": screens, "seen": seen}
    (args.out / "visible_screen.json").write_text(json.dumps(report, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(json.dumps({"monitor": report["monitor"], **seen}))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
