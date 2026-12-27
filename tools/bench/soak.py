"""The long run: many profiles browse for hours, some stopping and starting again all the time, while the memory, the
handles and the processes of the service and its engines are sampled (docs/performance.md).

Usage: python tools/bench/soak.py --out <folder> --hidden <log> --lbd <lbd> --engine-exe <chrome>
                                  [--hours 24] [--profiles 50] [--at-once 50] [--restart-seconds 60]
With more profiles than run at once they take turns: one stops, the one that has rested longest starts. Every profile
that comes back must find its data and look like the same computer.
Writes every sample to `samples.jsonl` at once and the verdict to `soak.json`; exit code 1 when the service grew by more
than 5 %, a profile crashed or came back changed, or an engine process stayed behind. The run ends early, with its
verdict, when the computer's free memory goes below 10 %.
"""

from __future__ import annotations

import json
import random
import sys
import threading
import time
from collections import deque

import options
import summary
from browser import Browser, ConnectionClosed
from continuity import LOOKS
from machine import free_memory_percent
from pages import Site
from processes import descendants, snapshot

LEAST_FREE = 10
WARM_UP = 10 * 60


class Run:
    def __init__(self, settings, browser: Browser, site: Site):
        self.settings, self.browser, self.site = settings, browser, site
        self.end = time.monotonic() + settings.hours * 3600
        self.crashes = self.errors = self.visits = self.restarts = self.changed = 0
        self.running: set[str] = set()
        self.resting: deque[str] = deque()
        self.arriving: set[str] = set()   # started and not yet recognised: nobody else opens a page there
        self.faces: dict[str, dict] = {}
        self.samples: list[dict] = []
        self.random = random.Random(7)   # the same walk every time
        self.stopping = threading.Event()

    def going_on(self) -> bool:
        return time.monotonic() < self.end and not self.stopping.is_set()

    def follow_states(self) -> None:
        """Counts the profiles that run and those whose engine ended by itself."""
        while True:
            try:
                event = self.browser.client.next_event()
            except ConnectionClosed:   # the run is over
                return
            if event.name != "profile.state":
                continue
            profile, status = event.params["id"], event.params["status"]
            (self.running.add if status == "running" else self.running.discard)(profile)
            if status == "crashed":
                self.crashes += 1
                print("crashed:", event.params, flush=True)

    def wait_for(self, profile: str, running: bool, seconds: float = 300) -> bool:
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if (profile in self.running) == running:
                return True
            time.sleep(0.2)
        return False

    def start(self, profile: str) -> None:
        self.arriving.add(profile)
        try:
            self.browser.call("profiles.start", profile=profile, window_mode="offscreen")
            if not self.wait_for(profile, True):
                raise RuntimeError(f"{profile} did not start")
            self.recognise(profile)
        finally:
            self.arriving.discard(profile)

    def recognise(self, profile: str) -> None:
        """The first time a profile leaves its mark at the site; later it must find it and look as it did then."""
        self.browser.call("pages.navigate", profile=profile, url=self.site.url("/shop/1"))
        face = self.browser.evaluate(profile, LOOKS)
        if profile not in self.faces:
            self.browser.evaluate(profile, f"localStorage.mark = '{profile}'")
            self.faces[profile] = face | {"mark": profile}
            return
        face["mark"] = self.browser.evaluate(profile, "localStorage.mark || null")
        differences = {name: (before, face.get(name)) for name, before in self.faces[profile].items()
                       if face.get(name) != before}
        if differences:
            self.changed += 1
            print(f"{profile} came back changed: {differences}", flush=True)

    def visit(self, profile: str) -> None:
        """What a person does with a page: opens it, reads on, sometimes in a second tab."""
        url = self.site.url(f"/shop/{self.random.randint(1, 8)}")
        if self.random.random() < 0.2:
            page = self.browser.call("pages.open", profile=profile, url=url)["id"]
            self.browser.call("pages.close", profile=profile, page=page)
        else:
            self.browser.call("pages.navigate", profile=profile, url=url)
        self.browser.call("tracer.snapshot", profile=profile)
        self.visits += 1

    def browse(self) -> None:
        while self.going_on():
            ready = sorted(self.running - self.arriving)
            for profile in self.random.sample(ready, min(4, len(ready))):
                self.attempt(self.visit, profile)
            time.sleep(0.5)

    def restart(self) -> None:
        while self.going_on():
            self.stopping.wait(self.settings.restart_seconds)
            if self.running and self.going_on():
                profile = self.random.choice(sorted(self.running))
                self.attempt(self.change_over, profile)

    def change_over(self, leaving: str) -> None:
        """One profile stops and the one that has rested longest starts: the same one when all of them run."""
        self.browser.call("profiles.stop", profile=leaving)
        if not self.wait_for(leaving, False):
            raise RuntimeError(f"{leaving} did not stop")
        self.resting.append(leaving)
        self.start(self.resting.popleft())
        self.restarts += 1

    def attempt(self, action, profile: str) -> None:
        """A visit to a profile that is being restarted fails, and that is part of the run."""
        try:
            action(profile)
        except Exception as error:  # noqa: BLE001 (counted; the run goes on)
            self.errors += 1
            print(f"{action.__name__}: {type(error).__name__}: {error}", flush=True)

    def sample(self, begun: float) -> None:
        usage = self.browser.usage()
        entry = {"seconds": round(time.monotonic() - begun), "running": len(self.running),
                 "service_bytes": usage.service.private_bytes, "service_handles": usage.service.handles,
                 "engine_bytes": usage.engine.private_bytes, "engine_handles": usage.engine.handles,
                 "engine_processes": usage.engine.processes, "free_percent": free_memory_percent(),
                 "visits": self.visits, "restarts": self.restarts, "errors": self.errors, "crashes": self.crashes,
                 "changed": self.changed, "met": len(self.faces)}
        self.samples.append(entry)
        with open(self.settings.out / "samples.jsonl", "a", encoding="utf-8", newline="\n") as out:
            out.write(json.dumps(entry) + "\n")
        if entry["free_percent"] < LEAST_FREE:
            print(f"only {entry['free_percent']} % of the memory is free: the run ends", flush=True)
            self.stopping.set()

    def go(self) -> None:
        threading.Thread(target=self.follow_states, daemon=True).start()
        self.resting.extend(self.browser.create(f"soak-{number}") for number in range(self.settings.profiles))
        for _ in range(min(self.settings.at_once, self.settings.profiles)):
            if self.going_on():
                self.attempt(self.start, self.resting.popleft())
        work = [threading.Thread(target=target) for target in (self.browse, self.restart)]
        for thread in work:
            thread.start()
        begun = time.monotonic()
        while self.going_on():
            self.sample(begun)
            self.stopping.wait(self.settings.sample_seconds)
        self.stopping.set()
        for thread in work:
            thread.join(600)


def settled(samples: list[dict]) -> list[dict]:
    """The samples after the caches filled; all of a run too short for that."""
    return [sample for sample in samples if sample["seconds"] >= WARM_UP] or samples


def extra(parser) -> None:
    parser.add_argument("--hours", type=float, default=24)
    parser.add_argument("--profiles", type=int, default=50)
    parser.add_argument("--at-once", type=int, default=50, help="how many of them run at the same time")
    parser.add_argument("--sample-seconds", type=float, default=60)
    parser.add_argument("--restart-seconds", type=float, default=60, help="how often one profile stops and starts")


def main() -> int:
    settings = options.read(__file__, __doc__, extra)
    with Site() as site, Browser(settings) as browser:
        run = Run(settings, browser, site)
        run.go()
        engines = {process.id for process in descendants(browser.service.process.pid, snapshot())}
    time.sleep(5)
    orphans = [process for process in snapshot() if process.id in engines and process.name == settings.exe.name]
    result = summary.long_run(settled(run.samples), run.crashes, len(orphans), run.changed)
    looks = {json.dumps(face | {"mark": ""}, sort_keys=True) for face in run.faces.values()}
    result |= {"engine": settings.version, "profiles": settings.profiles, "at once": settings.at_once,
               "met": len(run.faces), "different looks": len(looks), "visits": run.visits,
               "restarts": run.restarts, "errors": run.errors, "samples": len(run.samples)}
    (settings.out / "soak.json").write_text(json.dumps(result, indent=1), encoding="utf-8", newline="\n")
    print(json.dumps(result, indent=1))
    return 1 if result["faults"] else 0


if __name__ == "__main__":
    sys.exit(main())
