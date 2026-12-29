"""Tries the installer on the temporary Windows machine of a GitHub job: it installs and removes programs of the current
user, so it refuses to run anywhere else.

Usage: python ci/program_try.py install <folder>          installs, looks at what is there, removes
       python ci/program_try.py update <older> <newer>    installs the older, lets it update itself, removes
The folders are outputs of `ci/program_build.py`; those of `update` are built with `--trial` (`program_running.ENDPOINT`).
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import winreg
from pathlib import Path

import program_windows
from program_build import UPDATES
from program_running import Program, close, downloads, expect, only_on_a_temporary_machine, serve, wait_for

PRODUCT = "Luzarix Browser"
UNINSTALL = rf"Software\Microsoft\Windows\CurrentVersion\Uninstall\{PRODUCT}"
MANAGER = "luzarix-browser-manager.exe"
PROGRAM = Path(os.environ.get("LOCALAPPDATA", ".")) / "Programs" / PRODUCT
INSTALLED = Program(PROGRAM, MANAGER)
DATA = Path(os.environ.get("LOCALAPPDATA", ".")) / PRODUCT
FILES = (MANAGER, "lbd.exe", "lbctl.exe", "lb-mcp.exe", "LICENSE.txt", "NOTICE.txt", "THIRD-PARTY.txt", "uninstall.exe")
PROFILE = "Kept over the update"
INSTALLER = PRODUCT + "-{}-installer.exe"   # the name Tauri's updater gives the downloaded one


def registry(path: str, name: str = "") -> str | None:
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, path) as key:
            return winreg.QueryValueEx(key, name)[0]
    except OSError:
        return None


def installed_version() -> str | None:
    return registry(UNINSTALL, "DisplayVersion")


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


def try_install(folder: Path) -> None:
    install(folder)
    manager = INSTALLED.start()
    expect("the service is the installed one", INSTALLED.service_version() == installed_version())
    close(manager)
    remove()


def try_update(older: Path, newer: Path) -> None:
    version = json.loads((newer / UPDATES).read_text(encoding="utf-8"))["version"]
    installer = next(newer.glob("*-setup.exe")).name
    install(older)
    before = installed_version()
    expect(f"{version} is newer than {before}", version != before)
    serve(newer)
    manager = INSTALLED.start()
    expect("a profile is created", INSTALLED.lbctl("profiles", "create", PROFILE))
    downloads(installer)
    expect("nothing is installed while the manager runs", installed_version() == before)
    close(manager)
    wait_for("the update is installed when the manager closes", lambda: installed_version() == version, 120)
    wait_for("the installer has ended", lambda: not program_windows.processes(INSTALLER.format(version)), 60)
    expect("the older service went on through the update", INSTALLED.service_version() == before)
    manager = INSTALLED.start()
    wait_for("the older service gives way to the new one", lambda: INSTALLED.service_version() == version, 60)
    expect("the profile is still there", PROFILE in json.dumps(INSTALLED.lbctl("profiles", "list")))
    close(manager)
    remove()


def main(arguments: list[str]) -> int:
    only_on_a_temporary_machine()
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
