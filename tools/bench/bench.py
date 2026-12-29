"""Measures the service and the engine of this computer: start of a profile, memory of a profile, latency of input,
frames and the tracer, and what the idle service takes (docs/development/performance.md).

Usage: python tools/bench/bench.py --out <folder> --hidden <log> --lbd <lbd> --engine-exe <chrome> [--before <json>]
Writes `bench.json`; exit code 1 when a target is missed or, with `--before`, something became more than 5 % worse.
"""

from __future__ import annotations

import json
import sys
import time

import options
import summary
from browser import Browser
from machine import now_ms
from pages import Site

PROFILES = 5
KEYS = 60
FIELD_AT = {"x": 60, "y": 18}
SNAPSHOTS = 40
SETTLE = 8
FIRST_LOADS = 300
LOOKUP_KEPT = 65   # the service holds the GeoIP database for a minute after the last lookup


def busy_percent(browser: Browser, seconds: float) -> float:
    first = browser.usage().service.cpu_seconds
    time.sleep(seconds)
    return (browser.usage().service.cpu_seconds - first) / seconds * 100


def idle(browser: Browser) -> dict:
    """Once the service has nothing left to do: its very first start loads Widevine and the translation models."""
    until = time.monotonic() + FIRST_LOADS
    while busy_percent(browser, SETTLE) > 5 and time.monotonic() < until:
        pass
    return {"service_idle_cpu_percent": busy_percent(browser, 10),
            "service_idle_mb": browser.usage().service.private_bytes / summary.MB}


def first_starts_and_memory(browser: Browser, site: Site) -> tuple[list[str], dict]:
    """The first start of a profile also finds out where its route comes out. It opens Chrome's new tab, a page of its
    own with more in it than many a site: the target of an empty profile is that of `about:blank`."""
    profiles = [browser.create(f"bench-{number}") for number in range(PROFILES)]
    times = [browser.start(profile) for profile in profiles]
    memory = {"profile_new_tab_mb": memory_of_one(browser)}
    for name, addresses in (("profile_blank_mb", ["about:blank"] * PROFILES),
                            ("profile_site_mb", [site.url(f"/shop/{number}") for number in range(1, PROFILES + 1)])):
        for profile, address in zip(profiles, addresses):
            browser.call("pages.navigate", profile=profile, url=address)
        memory[name] = memory_of_one(browser)
    return profiles, memory | {"first_start_ms": summary.median(times),
                               "engine_processes": browser.usage().engine.processes}


def memory_of_one(browser: Browser) -> float:
    """What each of the profiles holds once its page has settled, in MB."""
    time.sleep(SETTLE)
    return browser.usage().engine.private_bytes / PROFILES / summary.MB


def later_starts(browser: Browser, profiles: list[str]) -> dict:
    times = []
    for profile in profiles:
        browser.stop(profile)
        times.append(browser.start(profile))
    return {"start_ms": summary.median(times)}


def input_latency(browser: Browser, site: Site, profile: str) -> dict:
    """From the call to the event in the page. Both clocks are the computer's; the page's has steps of 0.1 ms."""
    browser.call("pages.navigate", profile=profile, url=site.url("/keys"))
    time.sleep(0.5)   # the first paint: Chrome drops the keys before it
    browser.call("input.mouse", profile=profile, event={"action": "click", **FIELD_AT, "button": "left",
                                                        "click_count": 1})
    called = []
    for _ in range(KEYS):
        called.append(now_ms())
        browser.call("input.key", profile=profile, event={"action": "press", "code": "KeyA"})
        time.sleep(0.03)
    until = time.monotonic() + 5
    while len(seen := browser.evaluate(profile, "seen")) < KEYS and time.monotonic() < until:
        time.sleep(0.1)
    if len(seen) != KEYS:
        raise RuntimeError(f"{len(seen)} of {KEYS} keys reached the page")
    late = [at - call for call, at in zip(called, seen, strict=True)]
    return {"input_p50_ms": summary.percentile(late, 50), "input_p95_ms": summary.percentile(late, 95)}


def tracer(browser: Browser, profile: str) -> dict:
    times = []
    for _ in range(SNAPSHOTS):
        begun = time.perf_counter()
        browser.call("tracer.snapshot", profile=profile)
        times.append((time.perf_counter() - begun) * 1000)
    return {"tracer_p50_ms": summary.percentile(times, 50), "tracer_p95_ms": summary.percentile(times, 95)}


def frames(browser: Browser, site: Site, profile: str, seconds: int = 8) -> dict:
    browser.call("pages.navigate", profile=profile, url=site.url("/motion"))
    delivery = browser.call("frames.open", profile=profile, kind="ring", max_fps=60)["frames"]
    stats = [browser.client.wait_event("frames.stats", lambda p: p["frames"] == delivery, 10).params
             for _ in range(seconds)][2:]
    browser.call("frames.close", profile=profile, frames=delivery)
    return {"frame_ms": summary.median(entry["latency_ms"] for entry in stats),
            "frames_per_second": summary.median(entry["fps"] for entry in stats)}


def told(figures: dict) -> dict:
    """A run that breaks off leaves what it measured so far in its log."""
    print(figures, flush=True)
    return figures


def measure(settings) -> dict:
    with Site() as site, Browser(settings) as browser:
        measured = told(idle(browser))
        profiles, memory = first_starts_and_memory(browser, site)
        looked_up = time.monotonic()
        measured |= told(memory) | told(tracer(browser, profiles[1]))
        measured |= told(input_latency(browser, site, profiles[2])) | told(frames(browser, site, profiles[3]))
        measured |= told(later_starts(browser, profiles))
        for profile in profiles:
            browser.stop(profile)
            browser.call("profiles.delete", profile=profile)
        time.sleep(max(0.0, looked_up + LOOKUP_KEPT - time.monotonic()))
        measured |= told({"service_used_mb": browser.usage().service.private_bytes / summary.MB})
    return {name: round(value, 2) for name, value in measured.items()}


def main() -> int:
    settings = options.read(__file__, __doc__)
    measured = measure(settings)
    before = json.loads(settings.before.read_text(encoding="utf-8"))["measured"] if settings.before else {}
    faults = summary.misses(measured) + summary.regressions(measured, before)
    result = {"engine": settings.version, "measured": measured, "targets": summary.TARGETS, "faults": faults}
    (settings.out / "bench.json").write_text(json.dumps(result, indent=1), encoding="utf-8", newline="\n")
    print(json.dumps(result, indent=1))
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
