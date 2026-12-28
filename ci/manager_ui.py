"""Runs the checks of the manager's interface (`apps/manager/tests/ui/`) in its real window on the desktop of a GitHub
job, against the fake engine, and keeps pictures of what was on the screen.

Usage: python ci/manager_ui.py <output folder>
Starts `npm run app:try` (which builds what is missing) and ends it; exit code 1 when a check failed.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

MANAGER = Path(__file__).resolve().parents[1] / "apps" / "manager"
SERVICE = MANAGER.parents[1] / "service"
PORT = 9344
ENDPOINT = r"\\.\pipe\luzarix-browser-try"
DATA = Path(os.environ.get("LOCALAPPDATA", ".")) / "Luzarix Browser (try)"
ARRIVING_DATA = DATA.with_name("Luzarix Browser (try, arriving)")
BUILD_SECONDS = 45 * 60
CHECK_SECONDS = 240
MANY = "Many"
# The first-run notice is there only before the other checks close it.
CHECKS: dict[str, list[str]] = {
    "welcome": ["welcome-check.mjs"],
    "title": ["title-check.mjs"],
    "pictures": ["pictures.mjs", "--shots"],
    "folders": ["folders-check.mjs", "--shots"],
    "new profile": ["create-check.mjs", "--shots"],
    "editor": ["editor-check.mjs", "--shots"],
    "live": ["live-check.mjs", "--shots"],
    "data": ["data-check.mjs", "--shots"],
    "extensions": ["extensions-check.mjs", "--shots"],
    "check screen": ["check-screen.mjs", "--shots"],
    "proxies": ["proxies-check.mjs", "--shots"],
    "proxy label": ["proxy-label-check.mjs", "--shots"],
    "screens": ["screens-check.mjs", "--shots"],
    "settings": ["settings-check.mjs", "--shots"],
    "transfer": ["transfer-check.mjs", "--shots"],
    "fifty at once": ["profiles-check.mjs", "bulk", MANY],
}
# Against a service whose first engine comes slowly from a test channel (`app:try -- --arriving`).
ARRIVING_CHECKS = {"arriving engine": ["arrival-check.mjs", "--shots"]}
PICTURE = ("Add-Type -AssemblyName System.Windows.Forms, System.Drawing; "
           "$b = [Windows.Forms.SystemInformation]::VirtualScreen; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; "
           "[Drawing.Graphics]::FromImage($i).CopyFromScreen($b.Location, [Drawing.Point]::Empty, $b.Size); "
           "$i.Save('{file}')")


def window_ready() -> bool:
    try:
        with urllib.request.urlopen(f"http://127.0.0.1:{PORT}/json", timeout=2) as answer:
            return any(target["type"] == "page" for target in json.load(answer))
    except OSError:
        return False


def wait_for_window(program: subprocess.Popen) -> None:
    end = time.monotonic() + BUILD_SECONDS
    while not window_ready():
        if program.poll() is not None or time.monotonic() > end:
            raise SystemExit(f"FAILED: the manager did not open its window (exit code {program.poll()})")
        time.sleep(1)
    time.sleep(3)   # its first screen


def many_profiles(environment: dict[str, str]) -> None:
    target = Path(os.environ.get("CARGO_TARGET_DIR", SERVICE / "target"))
    for number in range(50):
        subprocess.run([str(target / "debug" / "lbctl.exe"), "--no-start", "profiles", "create", f"{MANY} {number}"],
                       env=environment, check=True, stdout=subprocess.DEVNULL, timeout=60)


def picture(file: Path) -> None:
    """The whole screen: the pictures of DevTools have no page of a live view in them."""
    subprocess.run(["powershell", "-NoProfile", "-Command", PICTURE.replace("{file}", str(file))], check=False)


def check(name: str, arguments: list[str], environment: dict[str, str], out: Path) -> bool:
    folder = out / name.replace(" ", "-")
    folder.mkdir(parents=True, exist_ok=True)
    script, *rest = arguments
    command = ["node", f"tests/ui/{script}", *rest, *([str(folder)] if rest == ["--shots"] else [])]
    print(f"::group::{name}", flush=True)
    try:
        passed = subprocess.run(command, cwd=MANAGER, env=environment, timeout=CHECK_SECONDS).returncode == 0
    except subprocess.TimeoutExpired:
        passed = False
    picture(folder / "screen.png")
    print(f"::endgroup::\n{'ok  ' if passed else 'FAIL'} {name}", flush=True)
    return passed


def trial(checks: dict[str, list[str]], out: Path, data: Path, endpoint: str, *options: str,
          **settings: str) -> list[str]:
    """Starts the manager, runs the checks in it and ends it. Returns the names of those that failed."""
    environment = {**os.environ, "LB_API_ENDPOINT": endpoint, "LB_DATA_DIR": str(data)}
    program = subprocess.Popen(" ".join(["npm run app:try", *options]), cwd=MANAGER, shell=True,
                               env={**os.environ, **settings})
    failed = []
    try:
        wait_for_window(program)
        for name, script in checks.items():
            if MANY in script:   # only now: they would push the others' profiles off the screen
                many_profiles(environment)
            if not check(name, script, environment, out):
                failed.append(name)
    finally:
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(program.pid)], check=False, capture_output=True)
        if (data / "logs").is_dir():
            shutil.copytree(data / "logs", out / "service-logs" / data.name, dirs_exist_ok=True)
    return failed


def main(arguments: list[str]) -> int:
    if os.environ.get("GITHUB_ACTIONS") != "true" or len(arguments) != 1:
        raise SystemExit(__doc__ + "It opens windows: only on the machine of a GitHub job.")
    out = Path(arguments[0]).resolve()
    failed = trial(CHECKS, out, DATA, ENDPOINT)
    # The download stands still until the check comes to it, however long the window takes to open.
    failed += trial(ARRIVING_CHECKS, out, ARRIVING_DATA, f"{ENDPOINT}-arriving", "--", "--arriving", LB_TRY_HELD="1")
    count = len(CHECKS) + len(ARRIVING_CHECKS)
    print(f"failed: {', '.join(failed)}" if failed else f"{count} checks passed", flush=True)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
