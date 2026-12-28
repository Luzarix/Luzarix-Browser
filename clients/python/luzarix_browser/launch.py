"""Starting the service when none runs (docs/reference/api.md "Transport"): `lbd` detached from this process, so it
outlives the client; a second `lbd` finds the endpoint taken and exits."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

from .errors import ServiceUnavailable

LBD_VARIABLE = "LB_LBD"


def installed_lbd() -> Path | None:
    """The `lbd` in the installer's default folder (Windows), if the program is installed there."""
    local = os.environ.get("LOCALAPPDATA")
    if sys.platform != "win32" or not local:
        return None
    program = Path(local, "Programs", "Luzarix Browser", "lbd.exe")
    return program if program.is_file() else None


def lbd_path() -> Path:
    """The `lbd` to start: `LB_LBD`, else the one on the PATH, else the installed one."""
    explicit = os.environ.get(LBD_VARIABLE)
    if explicit:
        return Path(explicit)
    found = shutil.which("lbd") or installed_lbd()
    if not found:
        raise ServiceUnavailable("Luzarix Browser is not installed in its default folder (set LB_LBD to its lbd)")
    return Path(found)


def start_detached(program: Path) -> None:
    """Starts `program` with no console and no ties to this process."""
    if not program.exists():
        raise ServiceUnavailable(f"{program} does not exist")
    options: dict = {"stdin": subprocess.DEVNULL, "stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    if sys.platform == "win32":
        base = subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP
        try:
            # Leave the caller's job when its rules allow it; start inside it when they do not.
            subprocess.Popen([str(program)], creationflags=base | 0x01000000, close_fds=True, **options)
            return
        except PermissionError:
            options["creationflags"] = base
    else:
        options["start_new_session"] = True
    subprocess.Popen([str(program)], close_fds=True, **options)
