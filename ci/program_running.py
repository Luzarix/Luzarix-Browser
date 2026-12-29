"""A copy of the program under trial (`program_try.py`, `program_try_archives.py`): its folder, its service and its
window, and the page of releases it hears of a newer version from."""

from __future__ import annotations

import functools
import http.server
import json
import os
import subprocess
import threading
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import program_windows
from program_build import UPDATES

PORT = 8765
ENDPOINT = f"http://127.0.0.1:{PORT}/{UPDATES}"


def only_on_a_temporary_machine() -> None:
    if os.environ.get("GITHUB_ACTIONS") != "true":
        raise SystemExit("this installs and starts programs: only on the temporary machine of a GitHub job")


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


@dataclass(frozen=True)
class Program:
    """A copy of the program in `folder`, whose window is opened by `manager`."""

    folder: Path
    manager: str

    def lbctl(self, *arguments: str, start: bool = False) -> dict | list | None:
        """The answer of the copy's service; `None` when none runs (`start`: then one is started)."""
        command = [str(self.folder / "lbctl.exe"), *([] if start else ["--no-start"]), "--json", *arguments]
        done = subprocess.run(command, capture_output=True, encoding="utf-8", timeout=60)
        return json.loads(done.stdout) if done.returncode == 0 else None

    def service_version(self) -> str | None:
        info = self.lbctl("service", "info")
        return info["version"] if info else None

    def start(self) -> subprocess.Popen:
        manager = subprocess.Popen([str(self.folder / self.manager)], cwd=self.folder)
        wait_for("the manager opens its window", lambda: program_windows.windows(manager.pid), 90)
        wait_for("the manager starts the service", self.service_version, 60)
        return manager


def close(manager: subprocess.Popen) -> None:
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


def downloads(name: str) -> None:
    """Waits until the manager has the file of the newer version and has checked it."""
    wait_for("the manager downloads the update by itself", lambda: name in Releases.served, 120)
    time.sleep(5)   # the signature of the file is checked after the download
