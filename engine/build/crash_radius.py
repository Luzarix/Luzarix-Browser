"""Crash blast radius of a pooled host (spike A-04): three profiles of one browser process each run a page that reports
a heartbeat; one renderer, then the GPU process, then the browser process are ended, and the check records which
profiles keep beating after each step. (In the isolated model every profile has its own process tree, so an ended
process reaches one profile at most.)

Usage: python engine/build/crash_radius.py --out <file.json> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session, processes

ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--screen-info={0,0 1920x1080 workAreaBottom=48}",
        "--do-not-de-elevate"]
PAGE = (b"<!doctype html><canvas id=c width=200 height=100></canvas><script>let n=0;const g=document.getElementById"
        b"('c').getContext('webgl');setInterval(()=>{g&&g.clear(g.COLOR_BUFFER_BIT);fetch('/report',{method:'POST',"
        b"body:JSON.stringify({p:location.search.slice(1),n:n++,gl:!!g&&!g.isContextLost()})})},300)</script>")
PROFILES = 3
OBSERVE = 4.0


class Stamped(list):
    """Reports with their arrival time (monotonic)."""

    def append(self, item):
        item["_at"] = time.monotonic()
        super().append(item)


def beating(pages: Pages, since: float) -> dict:
    """Profiles that reported after `since` (monotonic), with whether their WebGL context lived."""
    alive = {}
    for report in pages.reports:
        if report["_at"] >= since:
            alive[report["p"]] = report["gl"]
    return alive


def end_one(marker: str, kind: str) -> int | None:
    """Ends one process of the group whose command line names `kind` (`--type=renderer`, …); returns its pid."""
    for process in processes(marker):
        line = process["CommandLine"] or ""
        if (kind in line) if kind else ("--type=" not in line):
            subprocess.run(["taskkill", "/F", "/PID", str(process["ProcessId"])], capture_output=True)
            return process["ProcessId"]
    return None


def end_renderers(pages: Pages, marker: str) -> list[dict]:
    """Ends renderers one by one (spare and extension renderers serve no page) until a profile stops beating."""
    ended = []
    for _ in range(6):
        pid = end_one(marker, "--type=renderer")
        if pid is None:
            break
        mark = time.monotonic()
        time.sleep(2.5)
        alive = beating(pages, mark + 1.0)
        ended.append({"pid": pid, "beating": sorted(alive)})
        if len(alive) < PROFILES:
            break
    return ended


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    pages = Pages({"/": PAGE})
    pages.reports = Stamped()
    host = Session(args.exe, [*ARGS, "--profile-directory=P0"])
    steps = {}
    try:
        host.start(pages.url("/?P0"))
        pages.wait(1, 60)
        for index in range(1, PROFILES):
            subprocess.Popen([str(args.exe), f"--user-data-dir={host.profile}", *ARGS,
                              f"--profile-directory=P{index}", pages.url(f"/?P{index}")])
        time.sleep(6)
        steps["before"] = beating(pages, time.monotonic() - 2)
        steps["renderers_ended"] = end_renderers(pages, host.profile.name)
        for name, kind in (("gpu_process_ended", "--type=gpu-process"), ("browser_process_ended", "")):
            pid = end_one(host.profile.name, kind)
            mark = time.monotonic()
            time.sleep(OBSERVE)
            steps[name] = {"pid": pid, "beating": beating(pages, mark + 1.0)}
    finally:
        host.stop()
        pages.close()
    args.out.write_text(json.dumps(steps, indent=1), encoding="utf-8")
    print(json.dumps(steps, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
