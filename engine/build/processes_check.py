"""The processes of a host: `host.stats` measures every one of them, and an end nobody asked for is told.

One page keeps a processor busy, another is still. `host.stats` lists the browser, the GPU, the network and the renderer
processes with their memory, and the busy page's renderer with its processor time. Then the still page is sent to
`chrome://crash`, and after it the network process is ended from outside, as a computer without memory does.
Pass: the call that crashed the page fails at once; `host.child_crashed` names the renderer's process, its profile and
the page, then the network process; both pages load again, through the same gateway.

Usage: python engine/build/processes_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import os
import signal
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host
from local_gateway import LocalRoute
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b310"
# The work is a worker's: Chrome slows the timers of a page that nobody sees.
BUSY = b"""<!doctype html><title>busy</title><script>
const work = "setInterval(() => { const end = performance.now() + 60; while (performance.now() < end); }, 100)";
window.busy = new Worker(URL.createObjectURL(new Blob([work], {type: "text/javascript"})));</script>"""
STILL = b"<!doctype html><title>still</title><p>Nothing happens here.</p>"
KINDS = {"browser", "gpu", "network", "renderer"}
LEAST_MEMORY, LEAST_BUSY_PERCENT = 1 << 20, 20
MEASURE_SECONDS = 60
# A call that nobody answers ends after 30 s; a slow computer takes its time to write a crash down.
AT_ONCE_SECONDS = 20


def navigate(host: Host, page: str, url: str) -> str:
    """`ok`, or the kind of the error."""
    try:
        host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": url, "wait": "load"})
        return "ok"
    except EngineError as refused:
        return refused.kind


def busiest(processes: list[dict]) -> float:
    """The processor time of the busiest renderer of the profile."""
    return max((p["cpu_percent"] for p in processes if p["kind"] == "renderer" and p.get("profile") == PROFILE),
               default=0)


def measured(host: Host) -> list[dict]:
    """The processes once the page works and every one of them has started; the last answer when that never comes.

    Chrome keeps a spare renderer: the newest process of a list may be one that Windows is just making."""
    end = time.monotonic() + MEASURE_SECONDS
    while True:
        processes = host.call("host.stats", {})["processes"]
        started = {p["kind"] for p in processes} >= KINDS and all(p["memory_bytes"] > LEAST_MEMORY for p in processes)
        if (started and busiest(processes) > LEAST_BUSY_PERCENT) or time.monotonic() > end:
            return processes


def crash_told(host: Host, kind: str) -> dict:
    """The end of a process of `kind`: a graphics process that gives up on a computer without a GPU is not meant."""
    return host.wait_event("host.child_crashed", 60, lambda event: event.get("kind") == kind)


def crash_page(host: Host, page: str) -> dict:
    started = time.monotonic()
    answer = navigate(host, page, "chrome://crash")
    return {"answer": answer, "seconds": round(time.monotonic() - started, 1), "page": page,
            "told": crash_told(host, "renderer")}


def end_network(host: Host, processes: list[dict]) -> dict:
    pid = next(p["pid"] for p in processes if p["kind"] == "network")
    os.kill(pid, signal.SIGTERM)
    return {"pid": pid, "told": crash_told(host, "network")}


def run(exe: Path, work: Path) -> dict:
    pages, route = Pages({"/busy": BUSY, "/still": STILL}), LocalRoute({})
    host = Host(exe, work / "host", route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, [pages.url("/busy")],
                  restore_session=False)
        busy = host.wait_event("page.created", 30)["page"]["id"]
        still = host.call("pages.open", {"profile": PROFILE, "url": pages.url("/still"), "background": True})["id"]
        processes = measured(host)
        crashed = crash_page(host, still)
        network = end_network(host, processes)
        after = {"still": navigate(host, still, pages.url("/still")), "busy": navigate(host, busy, pages.url("/busy"))}
        return {"processes": processes, "crashed": crashed, "network": network, "after": after,
                "later": host.call("host.stats", {})["processes"]}
    finally:
        host.stop()
        pages.close()
        route.close()


def judged(seen: dict) -> dict[str, bool]:
    processes, crashed, network = seen["processes"], seen["crashed"], seen["network"]
    renderers = {p["pid"] for p in processes if p["kind"] == "renderer" and p.get("profile") == PROFILE}
    told, ended = crashed["told"], network["told"]
    return {"every kind of process is listed": {p["kind"] for p in processes} >= KINDS,
            "every process has its memory": all(p["memory_bytes"] > LEAST_MEMORY for p in processes),
            "the busy page is seen": busiest(processes) > LEAST_BUSY_PERCENT,
            "a page that crashes fails its call at once":
            crashed["answer"] == "navigation_failed" and crashed["seconds"] < AT_ONCE_SECONDS,
            "the crashed renderer is told": (told["kind"], told.get("profile"), told.get("pages"))
            == ("renderer", PROFILE, [crashed["page"]]) and told["pid"] in renderers,
            "the ended network process is told": (ended["kind"], ended["pid"]) == ("network", network["pid"]),
            "both pages load again": seen["after"] == {"still": "ok", "busy": "ok"},
            "the network process is a new one":
            network["pid"] not in {p["pid"] for p in seen["later"]} and "network" in {p["kind"] for p in seen["later"]}}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    seen = run(args.exe or common.dev_exe(), work_folder("lb-processes-"))
    checks = judged(seen)
    (args.out / "processes.json").write_text(json.dumps({"checks": checks, **seen}, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
