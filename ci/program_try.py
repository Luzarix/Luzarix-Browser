"""Tries the installer on the temporary Windows machine of a GitHub job: it installs and removes programs of the current
user, so it refuses to run anywhere else.

Usage: python ci/program_try.py install <folder>          installs, looks at what is there, removes
       python ci/program_try.py update <older> <newer>    installs the older, lets it update itself, removes
The folders are outputs of `ci/program_build.py`; those of `update` are built with `--endpoint` (`ENDPOINT` here).
"""

from __future__ import annotations

import functools
import http.server
import json
import os
import subprocess
import sys
import threading
import time
import winreg
from collections.abc import Callable
from pathlib import Path

import program_windows
from program_build import MANIFEST

PORT = 8765
ENDPOINT = f"http://127.0.0.1:{PORT}/{MANIFEST}"
PRODUCT = "Luzarix Browser"
UNINSTALL = rf"Software\Microsoft\Windows\CurrentVersion\Uninstall\{PRODUCT}"
PROGRAM = Path(os.environ.get("LOCALAPPDATA", ".")) / "Programs" / PRODUCT
DATA = Path(os.environ.get("LOCALAPPDATA", ".")) / PRODUCT
MANAGER = "luzarix-browser-manager.exe"
FILES = (MANAGER, "lbd.exe", "lbctl.exe", "lb-mcp.exe", "uninstall.exe")
PROFILE = "Kept over the update"
INSTALLER = PRODUCT + "-{}-installer.exe"   # the name Tauri's updater gives the downloaded one


def wait_for(what: str, condition: Callable[[], object], seconds: float = 60) -> object:
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        found = condition()
        if found:
            print(f"ok: {what}", flush=True)
            return found
        time.sleep(0.5)
    raise SystemExit(f"FAILED: {what} (not within {seconds:.0f} s)")


def expect(what: str, holds: object) -> None:
    if not holds:
        raise SystemExit(f"FAILED: {what}")
    print(f"ok: {what}", flush=True)


def registry(path: str, name: str = "") -> str | None:
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as key:
            return winreg.QueryValueEx(key, name)[0]
    except OSError:
        return None


def installed_version() -> str | None:
    return registry(UNINSTALL, "DisplayVersion")


def lbctl(*arguments: str) -> dict | list | None:
    """The API answer of a service that runs already; `None` when none does."""
    done = subprocess.run([str(PROGRAM / "lbctl.exe"), "--no-start", "--json", *arguments], capture_output=True,
                          encoding="utf-8", timeout=60)
    return json.loads(done.stdout) if done.returncode == 0 else None


def service_version() -> str | None:
    info = lbctl("service", "info")
    return info["version"] if info else None


def install(folder: Path) -> None:
    installer = next(folder.glob("*-setup.exe"))
    subprocess.run([str(installer), "/S"], check=True, timeout=300)
    missing = [name for name in FILES if not (PROGRAM / name).exists()]
    expect(f"{installer.name} installs into the programs of the user", not missing)
    expect("its files stay out of the data folder", not any((DATA / name).exists() for name in FILES))
    kind = registry(r"Software\Classes\.lbprofile") or ""
    command = registry(rf"Software\Classes\{kind}\shell\open\command") or ""
    expect("a profile file opens in the manager", MANAGER in command)


def remove() -> None:
    # `_?=` keeps the uninstaller in its folder, so that its end is the end of the work.
    subprocess.run(f'"{PROGRAM / "uninstall.exe"}" /S _?={PROGRAM}', check=True, timeout=300)
    expect("the program is removed from the list of programs", installed_version() is None)
    wait_for("the service has ended", lambda: not program_windows.processes("lbd.exe"), 20)
    left = [name for name in FILES[:-1] if (PROGRAM / name).exists()]
    expect(f"its files are gone {left or ''}", not left)
    expect("the profiles are kept", DATA.is_dir() and any(DATA.iterdir()))


def start_manager() -> subprocess.Popen:
    manager = subprocess.Popen([str(PROGRAM / MANAGER)], cwd=PROGRAM)
    wait_for("the manager opens its window", lambda: program_windows.windows(manager.pid), 90)
    wait_for("the manager starts the service", service_version, 60)
    return manager


def close_manager(manager: subprocess.Popen) -> None:
    program_windows.close(manager.pid)
    manager.wait(60)


class Releases(http.server.SimpleHTTPRequestHandler):
    """The folder of the newer version, as the release page would serve it."""

    served: list[str] = []

    def do_GET(self) -> None:  # noqa: N802
        super().do_GET()
        self.served.append(self.path.rsplit("/", 1)[-1])

    def log_message(self, *_: object) -> None:
        pass


def serve(folder: Path) -> None:
    handler = functools.partial(Releases, directory=str(folder))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()


def try_install(folder: Path) -> None:
    install(folder)
    manager = start_manager()
    expect("the service is the installed one", service_version() == installed_version())
    close_manager(manager)
    remove()


def try_update(older: Path, newer: Path) -> None:
    version = json.loads((newer / MANIFEST).read_text(encoding="utf-8"))["version"]
    installer = next(newer.glob("*-setup.exe")).name
    install(older)
    before = installed_version()
    expect(f"{version} is newer than {before}", version != before)
    serve(newer)
    manager = start_manager()
    expect("a profile is created", lbctl("profiles", "create", PROFILE))
    wait_for("the manager downloads the update by itself", lambda: installer in Releases.served, 120)
    time.sleep(5)   # the signature of the file is checked after the download
    expect("nothing is installed while the manager runs", installed_version() == before)
    close_manager(manager)
    wait_for("the update is installed when the manager closes", lambda: installed_version() == version, 120)
    wait_for("the installer has ended", lambda: not program_windows.processes(INSTALLER.format(version)), 60)
    expect("the older service went on through the update", service_version() == before)
    manager = start_manager()
    wait_for("the older service gives way to the new one", lambda: service_version() == version, 60)
    expect("the profile is still there", PROFILE in json.dumps(lbctl("profiles", "list")))
    close_manager(manager)
    remove()


def main(arguments: list[str]) -> int:
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("this installs programs: only on the temporary machine of a GitHub job")
    folders = [Path(argument).resolve() for argument in arguments[1:]]
    if arguments[:1] == ["install"] and len(folders) == 1:
        try_install(*folders)
    elif arguments[:1] == ["update"] and len(folders) == 2:
        try_update(*folders)
    else:
        raise SystemExit(__doc__)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
