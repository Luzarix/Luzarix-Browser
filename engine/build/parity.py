"""Parity of window modes on a built engine without the service (plan §7.6, spike A-01): the collector of the parity
tool runs in a page served from memory, once in a `visible` window on a hidden desktop (never on the user's screen)
and once `offscreen` with the screen the visible run saw; `lb-parity diff` compares the two collections.

Usage:
  python engine/build/parity.py run [--exe <chrome.exe>] [--out <folder>] [--on-desktop]   both modes + report
  python engine/build/parity.py collect --window visible|offscreen --out <file.json> [--screen-info <spec>]

The visible run is the reference: its screen becomes the offscreen screen (`--screen-info`, Chromium's syntax), so
both runs claim the same device. Every run also lists the engine's top-level windows on the caller's desktop: an
offscreen run must show none. `--on-desktop` puts the visible run on the caller's desktop instead of a hidden one: on
a CI runner nobody sees it, and Windows gives a window on a desktop nobody looks at no high-resolution timers (the
reference then drifts like no real visible window). The window always fits this computer's screen.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import subprocess
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session, top_level_windows

REPO = common.ENGINE.parent
COLLECTOR = (REPO / "service/tests/parity/src/collector.js").read_text(encoding="utf-8")
# After the collector, the page measures the frame rate precisely: the median of 240 requestAnimationFrame intervals.
FRAME_RATE = """
const post = (o) => fetch("/report", {method: "POST", body: JSON.stringify(o)});
collected.then(async (signals) => {
  await post(signals);
  const stamps = [];
  await new Promise((done) => {
    const tick = (t) => { stamps.push(t); stamps.length < 241 ? requestAnimationFrame(tick) : done(); };
    requestAnimationFrame(tick);
  });
  const gaps = stamps.slice(1).map((t, i) => t - stamps[i]).sort((a, b) => a - b);
  await post({rafMedianMs: gaps[gaps.length >> 1], rafSpanMs: stamps[stamps.length - 1] - stamps[0]});
});
"""
PAGE = ("<!doctype html><meta charset=\"utf-8\"><title>parity</title><p>Luzarix parity</p><script>\nconst collected =\n"
        + COLLECTOR + ";\n" + FRAME_RATE + "</script>").encode()
HIDDEN_DESKTOP = "luzarix-parity"
# Signals that follow the timers of the machine, not the window mode: a hosted runner's virtual machine gives a visible
# window coarse, varying timers (setTimeout late by 5-10 ms). With --on-desktop (CI) they are reported, not compared.
RUNNER_NOISE = ("timerDrift",)
WAIT_SECONDS = 90


def flatten(prefix: str, value, out: dict) -> None:
    """Objects become dotted names, arrays and plain values stay whole (as `lb_parity::signals`)."""
    if isinstance(value, dict):
        for name, member in value.items():
            flatten(f"{prefix}.{name}", member, out)
    else:
        out[prefix] = value


def window_args() -> list[str]:
    """A 1280x800 window, smaller where this computer's screen is (a hosted runner's is 1024x768): parity compares
    the two modes, not what Windows does to a window larger than its screen."""
    user32 = ctypes.windll.user32
    width, height = user32.GetSystemMetrics(0), user32.GetSystemMetrics(1)
    return ["--window-position=40,40", f"--window-size={min(1280, width - 80)},{min(800, height - 128)}"]


def collect(exe: Path, window: str, screen_info: str | None, refresh_rate: int | None = None,
            on_desktop: bool = False) -> dict:
    """Collects the signals of one run; returns {signals, frame_rate, windows_on_screen, seconds}."""
    pages = Pages({"/": PAGE})
    args = [*window_args(), f"--luzarix-window={window}"]
    if screen_info:
        args.append(f"--screen-info={screen_info}")
    if refresh_rate:
        args.append(f"--luzarix-refresh-rate={refresh_rate}")
    session = Session(exe, args, desktop=HIDDEN_DESKTOP if window == "visible" and not on_desktop else None)
    started = time.monotonic()
    try:
        session.start(pages.url("/"))
        arrived = pages.wait(2, WAIT_SECONDS)
        seconds = round(time.monotonic() - started, 1)
        on_screen = [w.__dict__ for w in top_level_windows(session.pids()) if w.on_screen]
    finally:
        session.stop()
        pages.close()
    if not arrived:
        raise SystemExit(f"{window}: no report from the page in {WAIT_SECONDS} s")
    signals: dict = {}
    for name, value in pages.reports[0].items():
        flatten(name, value, signals)
    frames = pages.reports[1]
    # 240 intervals: the span gives the rate more precisely than the median of timer-coarsened stamps.
    frames["hz"] = round(240_000 / frames["rafSpanMs"], 1)
    return {"signals": dict(sorted(signals.items())), "frame_rate": frames, "windows_on_screen": on_screen,
            "seconds": seconds}


def screen_spec(signals: dict) -> str:
    """The `--screen-info` spec of the screen a run saw."""
    width, height = signals["screen.width"], signals["screen.height"]
    left, top = signals["screen.availLeft"], signals["screen.availTop"]
    right = width - signals["screen.availWidth"] - left
    bottom = height - signals["screen.availHeight"] - top
    return (f"{{0,0 {width}x{height} devicePixelRatio={signals['window.devicePixelRatio']} "
            f"colorDepth={signals['screen.colorDepth']} workAreaLeft={left} workAreaTop={top} "
            f"workAreaRight={right} workAreaBottom={bottom}}}")


def diff(first: Path, second: Path, markdown: Path) -> int:
    """`lb-parity diff`; its exit code (0 equal, 1 different)."""
    command = ["cargo", "run", "-q", "-p", "lb-parity", "--", "diff", str(first), str(second),
               "--markdown", str(markdown)]
    return subprocess.run(command, cwd=REPO / "service").returncode


def write(path: Path, run: dict) -> None:
    path.write_text(json.dumps(run["signals"], indent=1, ensure_ascii=False), encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["run", "collect"])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--window", choices=["visible", "offscreen"], default="offscreen")
    parser.add_argument("--screen-info")
    parser.add_argument("--refresh-rate", type=int, help="the model's refresh rate in Hz (offscreen)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--on-desktop", action="store_true", help="the visible run on this desktop (CI runners)")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    if args.command == "collect":
        run = collect(args.exe, args.window, args.screen_info, args.refresh_rate)
        write(args.out, run)
        print(json.dumps({k: v for k, v in run.items() if k != "signals"}, indent=1))
        return 0
    args.out.mkdir(parents=True, exist_ok=True)
    visible = collect(args.exe, "visible", None, on_desktop=args.on_desktop)
    spec = screen_spec(visible["signals"])
    # The model claims the host's display: the refresh rate the visible window really got.
    refresh_rate = round(visible["frame_rate"]["hz"])
    offscreen = collect(args.exe, "offscreen", spec, refresh_rate)
    noise = {name: [visible["signals"].get(name), offscreen["signals"].get(name)] for name in RUNNER_NOISE}
    if args.on_desktop:
        for run in (visible, offscreen):
            for name in RUNNER_NOISE:
                run["signals"].pop(name, None)
    write(args.out / "visible.json", visible)
    write(args.out / "offscreen.json", offscreen)
    summary = {"runner_noise_visible_offscreen": noise, "screen_info": spec, "refresh_rate": refresh_rate, "visible_frame_rate": visible["frame_rate"],
               "offscreen_frame_rate": offscreen["frame_rate"], "visible_seconds": visible["seconds"],
               "offscreen_seconds": offscreen["seconds"], "offscreen_windows_on_screen": offscreen["windows_on_screen"]}
    (args.out / "summary.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    print(json.dumps(summary, indent=1))
    code = diff(args.out / "visible.json", args.out / "offscreen.json", args.out / "parity.md")
    return code if not offscreen["windows_on_screen"] else 1


if __name__ == "__main__":
    sys.exit(main())
