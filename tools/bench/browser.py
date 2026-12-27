"""The service under measurement with its engine, and the few things the bench and the long run do with profiles."""

from __future__ import annotations

import sys
import time
from pathlib import Path
from types import SimpleNamespace

DETECTION = Path(__file__).resolve().parents[1] / "detection"
sys.path.insert(0, str(DETECTION))
from engine_run import wait_for_widevine  # noqa: E402
from own_service import Client, OwnService  # noqa: E402

from luzarix_browser.errors import ConnectionClosed  # noqa: E402,F401 (for the long run)

import processes  # noqa: E402
from roles import roles  # noqa: E402

CLIENT_NAME = "bench/1"
EVENTS = ["profile.state", "frames.stats"]
ENDED = ("stopped", "crashed")


class Browser:
    """`with Browser(settings) as browser`: an own `lbd` with an own data folder; its engines end with the block.
    `keep`: the profiles that are there stay."""

    def __init__(self, settings: SimpleNamespace, keep: bool = False):
        self.settings, self.keep = settings, keep
        self.service = OwnService(settings.lbd, settings.exe, settings.version, settings.pipe, settings.data_dir,
                                  settings.out / "lbd.log")

    def __enter__(self) -> "Browser":
        self.service.__enter__()
        try:
            self.service.connect().close()   # it listens now
            self.client = Client.connect(CLIENT_NAME, events=EVENTS, start_service=False, endpoint=self.settings.pipe)
            wait_for_widevine(self.client, self.settings.widevine_seconds)
            for left in [] if self.keep else self.profiles():   # by a run that broke off
                self.call("profiles.delete", profile=left)
        except BaseException:
            self.service.__exit__()
            raise
        return self

    def __exit__(self, *_: object) -> None:
        try:
            self.client.call("service.shutdown", {"stop_profiles": True}, timeout=300)
            self.client.close()
        except Exception as error:  # noqa: BLE001 (the service is ended below in any case)
            print(f"the service did not shut down by itself: {error}", flush=True)
        self.service.__exit__()

    def call(self, method: str, timeout: float = 120, **params):
        return self.client.call(method, params, timeout=timeout)

    def usage(self) -> processes.Sample:
        return processes.sample(self.service.process.pid)

    def profiles(self) -> list[str]:
        """The ids of all profiles: without a limit the service names the first hundred."""
        return [profile["id"] for profile in self.call("profiles.list", limit=1000)["profiles"]]

    def create(self, name: str, **network) -> str:
        return self.call("profiles.create", meta={"name": name}, **network)["profile"]["id"]

    def engine_processes(self) -> dict[int, str]:
        """The processes of the engines, with what each is for."""
        ids = {process.id for process in processes.descendants(self.service.process.pid, processes.snapshot())}
        return roles(ids, self.settings.exe.name)

    def start(self, profile: str) -> float:
        """Starts a profile; the milliseconds until its first page is ready."""
        begun = time.perf_counter()
        self.call("profiles.start", profile=profile, window_mode="offscreen")
        self.wait_status(profile, "running")
        while True:
            pages = self.call("pages.list", profile=profile)["pages"]
            if pages and not pages[0]["loading"]:
                return (time.perf_counter() - begun) * 1000
            time.sleep(0.01)

    def wait_status(self, profile: str, wanted: str, seconds: float = 240) -> None:
        event = self.client.wait_event("profile.state", lambda p: p["id"] == profile
                                       and p["status"] in (wanted, *ENDED), seconds)
        if event.params["status"] != wanted:
            raise RuntimeError(f"profile {profile}: {event.params}")

    def stop(self, profile: str) -> None:
        self.call("profiles.stop", profile=profile)
        self.wait_status(profile, "stopped")

    def evaluate(self, profile: str, expression: str):
        return self.call("script.evaluate", profile=profile, expression=expression, world="main")["value"]
