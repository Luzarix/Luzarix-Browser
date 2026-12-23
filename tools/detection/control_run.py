"""The control run: Chrome for Testing with the switches of `launches.py` (no field-trial testing config, the seed's
launches) visits the same sites with the same settle times; the page text is `document.body.innerText`, read over
DevTools once the page loaded and settled. A fresh temporary profile folder, removed at the end."""

from __future__ import annotations

import shutil
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import browser_info
import devtools
import launches
import pagetext
import rundata
from sites import Site

LOAD_SECONDS = 60


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def browser_command(exe: Path, profile: Path, port: int, window_size: str, switches: list[str]) -> list[str]:
    # No sandbox: the sandbox cannot read an executable on a drive whose folders do not grant the AppContainer SIDs.
    return [str(exe), f"--user-data-dir={profile}", "--no-first-run", "--no-default-browser-check", "--no-sandbox",
            f"--window-size={window_size}", f"--remote-debugging-port={port}", *switches, "about:blank"]


def wait_for_load(page: devtools.Devtools) -> None:
    end = time.monotonic() + LOAD_SECONDS
    while time.monotonic() < end:
        try:
            if page.evaluate("document.readyState") == "complete":
                return
        except RuntimeError:
            pass  # the page is navigating; ask again
        time.sleep(1)


def visit(page: devtools.Devtools, site: Site, run: rundata.RunFolder, settle_factor: float) -> None:
    started = time.monotonic()
    try:
        page.call("Page.navigate", {"url": site.url})
        time.sleep(2)
        wait_for_load(page)
        time.sleep(site.settle_seconds * settle_factor)
        lines = pagetext.inner_text_lines(page.evaluate("document.body.innerText") or "")
        run.site_ok(site.name, lines, time.monotonic() - started)
        print(site.name, "ok", len(lines), "lines", flush=True)
    except Exception as error:  # noqa: BLE001 — one site failing must not stop the rest
        run.site_failed(site.name, error)
        print(site.name, "failed", error, flush=True)


def stop_browser(process: subprocess.Popen) -> None:
    process.terminate()
    time.sleep(2)
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/F", "/T", "/PID", str(process.pid)], capture_output=True, check=False)
    elif process.poll() is None:
        process.kill()
    try:
        process.wait(15)
    except subprocess.TimeoutExpired:
        pass


def run_control(settings, sites: list[Site]) -> int:
    """`settings`: exe, folder, port (0: any free), window_size, launches (a `launches.h` path or None), settle_factor."""
    switches = launches.control_switches(settings.launches)
    version = browser_info.browser_version(settings.exe)
    run = rundata.RunFolder(settings.folder, "control", browser=version, switches=switches)
    profile = Path(tempfile.mkdtemp(prefix="lb-detection-control-"))
    port = settings.port or free_port()
    process = subprocess.Popen(browser_command(settings.exe, profile, port, settings.window_size, switches))
    page = None
    try:
        page = devtools.Devtools(devtools.page_target(port))
        for site in sites:
            visit(page, site, run, settings.settle_factor)
    finally:
        if page:
            page.close()
        stop_browser(process)
        shutil.rmtree(profile, ignore_errors=True)
    return 0 if all(info["status"] == "ok" for info in run.data["sites"].values()) else 1
