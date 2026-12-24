"""A real `lbd` on a data folder and endpoint of its own, with the fake engine as the engine (the binaries come from
`cargo build --workspace` in service/). Tests that need it skip when the binaries are not built, and fail in CI (the variable `CI`), where they must be."""

from __future__ import annotations

import os
import subprocess
import sys
import tomllib
import uuid
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from luzarix_browser import Client  # noqa: E402
from luzarix_browser.errors import ServiceUnavailable  # noqa: E402

SERVICE = Path(__file__).resolve().parents[3] / "service"


def binaries() -> tuple[Path, Path] | None:
    """`lbd` and the fake engine of the workspace's debug build, or None when it is not built."""
    target = os.environ.get("CARGO_TARGET_DIR")
    if not target:
        config = SERVICE / ".cargo" / "config.toml"
        if config.exists():
            target = tomllib.loads(config.read_text(encoding="utf-8")).get("build", {}).get("target-dir")
    suffix = ".exe" if sys.platform == "win32" else ""
    folder = Path(target or SERVICE / "target") / "debug"
    lbd, engine = folder / f"lbd{suffix}", folder / f"lb-fake-engine{suffix}"
    return (lbd, engine) if lbd.exists() and engine.exists() else None


def built_or_skip() -> tuple[Path, Path]:
    """The binaries; without them the test is skipped on a developer's computer and fails in CI."""
    built = binaries()
    if built is None:
        missing = "lbd and lb-fake-engine are not built (cargo build --workspace in service/)"
        if os.environ.get("CI"):
            pytest.fail(missing)
        pytest.skip(missing)
    return built


class Service:
    """The environment of one test service: its data folder, endpoint and variables."""

    def __init__(self, data: Path, lbd: Path, engine: Path):
        name = f"lb-python-{os.getpid()}-{uuid.uuid4().hex[:8]}"
        self.data = data
        self.endpoint = rf"\\.\pipe\{name}" if sys.platform == "win32" else str(data / "lbd.sock")
        self.lbd = lbd
        self.variables = {"LB_DATA_DIR": str(data), "LB_API_ENDPOINT": self.endpoint, "LB_LBD": str(lbd),
                          "LB_ENGINE_EXECUTABLE": str(engine), "LB_GEO_OFFLINE": "1", "LB_QUIET_SECONDS": "30"}

    def connect(self, events=(), start_service: bool = False) -> Client:
        return Client.connect(client="python-tests/1.0", events=events, start_service=start_service,
                              endpoint=self.endpoint)

    def start(self) -> subprocess.Popen:
        """Runs `lbd` and returns once it answers."""
        process = subprocess.Popen([str(self.lbd)], env={**os.environ, **self.variables},
                                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for _ in range(100):
            try:
                self.connect().close()
                return process
            except ServiceUnavailable:
                if process.poll() is not None:
                    raise RuntimeError("lbd exited at start") from None
                import time  # noqa: PLC0415

                time.sleep(0.1)
        process.kill()
        raise RuntimeError("lbd did not answer")

    def stop(self, process: subprocess.Popen) -> None:
        try:
            with self.connect() as client:
                client.service.shutdown(stop_profiles=True)
        except Exception:  # the service may be gone already
            pass
        try:
            process.wait(timeout=15)
        except subprocess.TimeoutExpired:
            process.kill()


@pytest.fixture(scope="module")
def service(tmp_path_factory):
    environment = Service(tmp_path_factory.mktemp("lb-data"), *built_or_skip())
    process = environment.start()
    yield environment
    environment.stop(process)


@pytest.fixture
def client(service):
    with service.connect(events=["profile.*", "page.*"]) as connected:
        yield connected
