"""Row 7: the position a page with the geolocation permission gets is the model's, or unavailable when the profile
blocks it. A short run of its own (engine/tests/surfaces/geolocation/probe.html): the permission defaults the bundle
of probes checks stay untouched."""

from __future__ import annotations

import copy
import shutil
from pathlib import Path

from engine_session import Pages
from lbc_host import Host, Route
from surfaces_run import ARGS, PROFILE, SURFACES, driver_env
from work_folder import work_folder

# A position for check models that carry none.
SAMPLE = {"latitude": 40.7128, "longitude": -74.006, "accuracy_m": 35}
UNAVAILABLE = 2  # GeolocationPositionError.POSITION_UNAVAILABLE
REPORT_WAIT_S = 90


def with_position(model: dict) -> dict:
    out = copy.deepcopy(model)
    out["geolocation"] = dict(SAMPLE)
    return out


def run_geolocation(exe: Path, model: dict) -> dict | None:
    """What the probe page reported (None when it did not report)."""
    pages = Pages({"/": (SURFACES / "geolocation" / "probe.html").read_bytes()})
    route = Route()
    work = work_folder("lb-geolocation-")
    host = Host(exe, work, args=ARGS[:2], env=driver_env(model), route=route)
    try:
        host.start()
        host.open(PROFILE, model, host.profile_dir, ["about:blank"], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        url = pages.url("/")
        host.call("permissions.set", {"profile": PROFILE, "origin": url, "name": "geolocation", "state": "granted"})
        host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": url, "wait": "load"})
        return pages.reports[0] if pages.wait(1, REPORT_WAIT_S) else None
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def expected_position(model: dict) -> dict:
    position = model.get("geolocation")
    if not position:
        return {"error": UNAVAILABLE}
    return {"latitude": position["latitude"], "longitude": position["longitude"], "accuracy": position["accuracy_m"]}


def check_geolocation(checks, model: dict, seen: dict | None) -> None:
    checks.surface = "geolocation"
    expected = expected_position(model)
    checks.expect("geolocation: the model's position", (seen or {}).get("position") == expected,
                  [expected, seen])
