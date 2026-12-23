"""What the processes of an engine are for, by their command lines (Windows)."""

from __future__ import annotations

import json
import os
import re
import signal
import subprocess

QUERY = ("Get-CimInstance Win32_Process -Filter \"Name='{name}'\" | Select-Object ProcessId, CommandLine | "
         "ConvertTo-Json -Compress")


def role(command_line: str) -> str:
    """`browser`, `renderer`, `gpu-process`, or a utility's service (`network.mojom.NetworkService`)."""
    kind = re.search(r"--type=(\S+)", command_line)
    service = re.search(r"--utility-sub-type=(\S+)", command_line)
    return service[1] if service else kind[1] if kind else "browser"


def roles(ids: set[int], name: str) -> dict[int, str]:
    text = subprocess.run(["powershell", "-NoProfile", "-Command", QUERY.format(name=name)], check=True, text=True,
                          stdout=subprocess.PIPE, creationflags=subprocess.CREATE_NO_WINDOW).stdout
    found = json.loads(text or "[]")
    return {entry["ProcessId"]: role(entry["CommandLine"] or "") for entry in
            (found if isinstance(found, list) else [found]) if entry["ProcessId"] in ids}


def end(process: int) -> None:
    """Ends a process at once, as the task manager does."""
    os.kill(process, signal.SIGTERM)
