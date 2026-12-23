"""The check's own `lbd`: started from a given executable with its own endpoint and data folder, so it never reaches
the service a person works with. The environment of the shell is not trusted: every `LB_` variable is dropped and
the check's own are set. The client library of the repository (`clients/python`) talks to it."""

from __future__ import annotations

import os
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "clients" / "python"))
from luzarix_browser import Client, ServiceUnavailable  # noqa: E402
from luzarix_browser.errors import Timeout  # noqa: E402,F401 (for the callers)

CLIENT_NAME = "detection-check/1"
PIPE_FOLDER = "\\\\.\\pipe"


def endpoint_taken(endpoint: str) -> bool:
    """Whether something already listens at `endpoint` (a named pipe on Windows, a socket path elsewhere)."""
    if sys.platform == "win32":
        return endpoint.rsplit("\\", 1)[-1] in os.listdir(PIPE_FOLDER)
    return Path(endpoint).exists()


def service_environment(engine_exe: Path, engine_version: str, endpoint: str, data_dir: Path) -> dict[str, str]:
    env = {key: value for key, value in os.environ.items() if not key.startswith("LB_")}
    env.update({"LB_API_ENDPOINT": endpoint, "LB_DATA_DIR": str(data_dir), "LB_ENGINE_EXECUTABLE": str(engine_exe),
                "LB_ENGINE_VERSION": engine_version, "LB_LOG": "info"})
    return env


class OwnService:
    """`with OwnService(...) as service: client = service.connect()` — the process ends with the block."""

    def __init__(self, lbd: Path, engine_exe: Path, engine_version: str, endpoint: str, data_dir: Path, log: Path):
        self.lbd, self.endpoint, self.log = lbd, endpoint, log
        self.env = service_environment(engine_exe, engine_version, endpoint, data_dir)
        data_dir.mkdir(parents=True, exist_ok=True)
        self.process: subprocess.Popen | None = None

    def __enter__(self) -> "OwnService":
        if endpoint_taken(self.endpoint):
            raise RuntimeError(f"{self.endpoint} is already taken: choose another endpoint, this check only talks "
                               "to a service it started itself")
        with open(self.log, "wb") as out:
            self.process = subprocess.Popen([str(self.lbd)], env=self.env, stdout=out, stderr=subprocess.STDOUT)
        return self

    def connect(self, seconds: float = 30) -> Client:
        end = time.monotonic() + seconds
        while True:
            if self.process.poll() is not None:
                raise RuntimeError(f"the service exited with code {self.process.returncode}; see its log")
            try:
                return Client.connect(CLIENT_NAME, start_service=False, endpoint=self.endpoint)
            except ServiceUnavailable:
                if time.monotonic() > end:
                    raise
                time.sleep(0.3)

    def __exit__(self, *_exc) -> None:
        if self.process and self.process.poll() is None:
            time.sleep(2)
            if self.process.poll() is None:
                self.process.terminate()
                try:
                    self.process.wait(20)
                except subprocess.TimeoutExpired:
                    self.process.kill()
