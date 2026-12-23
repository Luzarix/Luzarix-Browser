"""The engine run: an own `lbd` with one fresh profile ("like this computer", the generator's defaults) visits the
sites one after another; each page's text is read from the engine's tracer (`tracer.snapshot`, no page script) after
the page had its settle time. Everything is closed at the end, also on failure."""

from __future__ import annotations

import sys
import time

import pagetext
import profile_info
import rundata
from own_service import OwnService, Timeout
from sites import Site

SNAPSHOT = {"scope": "text", "format": "text", "max_nodes": 40000}


def wait_for_widevine(client, seconds: float) -> str:
    """A real Chrome always has Widevine: the profile starts only once the service has the module."""
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        widevine = client.call("service.info", timeout=30).get("widevine")
        if widevine:
            return str(widevine)
        time.sleep(2)
    raise TimeoutError(f"service.info.widevine did not appear in {seconds:.0f} s")


def wait_for_running(client, profile: str, seconds: float = 240) -> None:
    end = time.monotonic() + seconds
    status = None
    while time.monotonic() < end:
        try:
            info = client.call("profiles.get", {"profile": profile}, timeout=30)
        except Timeout:
            continue  # a busy computer: the service answers late while the engine starts
        if info.get("status") != status:
            status = info.get("status")
            print("profile", status, flush=True)
        if status == "running":
            return
        if status in ("error", "stopped", "crashed"):
            raise RuntimeError(f"the profile did not start: {status} {info.get('error')}")
        time.sleep(2)
    raise TimeoutError("the profile did not reach running")


def read_page(client, profile: str) -> tuple[list[str], bool]:
    """The page's text lines and whether the model was cut at `max_nodes`."""
    snapshot = client.call("tracer.snapshot", {"profile": profile, **SNAPSHOT}, timeout=90)
    return pagetext.reading_lines(snapshot.get("text") or "")


def visit(client, profile: str, site: Site, run: rundata.RunFolder, settle_factor: float) -> None:
    started = time.monotonic()
    try:
        client.call("pages.navigate", {"profile": profile, "url": site.url, "wait": "load", "timeout_ms": 60000},
                    timeout=90)
        time.sleep(site.settle_seconds * settle_factor)
        lines, truncated = read_page(client, profile)
        run.site_ok(site.name, lines, time.monotonic() - started, truncated=truncated)
        print(site.name, "ok", len(lines), "lines", "(truncated)" if truncated else "", flush=True)
    except Exception as error:  # noqa: BLE001 — one site failing must not stop the rest
        run.site_failed(site.name, error)
        print(site.name, "failed", error, flush=True)


def attempt(client, method: str, params: dict) -> bool:
    try:
        client.call(method, params, timeout=60)
        return True
    except Exception as error:  # noqa: BLE001 — closing goes on whatever one step says
        print(method, "failed", error, file=sys.stderr, flush=True)
        return False


def close_profile(client, profile: str | None) -> None:
    """Stops the profile cleanly (killing it when that fails) and deletes it."""
    if not profile:
        return
    if not attempt(client, "profiles.stop", {"profile": profile, "timeout_ms": 20000}):
        attempt(client, "profiles.kill", {"profile": profile, "force": True})
    attempt(client, "profiles.delete", {"profile": profile, "force": True})


def run_engine(settings, sites: list[Site]) -> int:
    """`settings`: lbd, exe, version, folder, pipe, data_dir, profile, window_mode, widevine_seconds, settle_factor."""
    run = rundata.RunFolder(settings.folder, "engine", browser=settings.version)
    profile = None
    with OwnService(settings.lbd, settings.exe, settings.version, settings.pipe, settings.data_dir,
                    settings.folder / "lbd.log") as service:
        client = service.connect()
        try:
            run.set_meta(widevine=wait_for_widevine(client, settings.widevine_seconds))
            name = {"name": f"detection-check-{int(time.time())}"}
            info = client.call("profiles.create", {**settings.profile, "meta": name}, timeout=60)
            profile = profile_info.profile_id(info)
            (settings.folder / "profile.json").write_text(rundata.dumps(info), encoding="utf-8", newline="\n")
            run.set_meta(profile=profile_info.profile_summary(info))
            client.call("profiles.start", {"profile": profile, "window_mode": settings.window_mode}, timeout=60)
            wait_for_running(client, profile)
            time.sleep(5)
            for site in sites:
                visit(client, profile, site, run, settings.settle_factor)
        finally:
            close_profile(client, profile)
            attempt(client, "service.shutdown", {"stop_profiles": True})
            client.close()
    return 0 if all(info["status"] == "ok" for info in run.data["sites"].values()) else 1
