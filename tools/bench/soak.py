"""The long run: many profiles browse for hours, some stopping and starting again all the time, while the memory, the
handles and the processes of the service and its engines are sampled (docs/performance.md).

Usage: python tools/bench/soak.py --out <folder> --hidden <log> --lbd <lbd> --engine-exe <chrome>
                                  [--hours 24] [--profiles 50] [--at-once 50] [--restart-seconds 60] [--go-on]
With more profiles than run at once they take turns: one stops, the one that has rested longest starts. Every profile
that comes back must find its data and look like the same computer.
Writes every sample to `samples.jsonl` at once and the verdict to `soak.json`; exit code 1 when the service grew by more
than 5 %, a profile crashed or came back changed, or an engine process stayed behind. The run ends early, with its
verdict, when the computer's free memory goes below 10 %. A file `stop` in the folder breaks it off (exit code 2); with
`--go-on` that run, or one the power cut off, goes on with the same profiles and has the rest of its hours.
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
from processes import descendants, outlasting, snapshot
from record import COUNTED, Record

LEAST_FREE = 10
WARM_UP = 10 * 60
LONG_LEG = 3600   # a shorter part of a run tells nothing about growth
BROKEN_OFF = 2


class Run:
    def __init__(self, settings, browser: Browser, site: Site, record: Record):
        self.settings, self.browser, self.site, self.record = settings, browser, site, record
        self.end = time.monotonic() + settings.hours * 3600 - record.done
        counted = record.counted()
        self.crashes, self.errors, self.changed = counted["crashes"], counted["errors"], counted["changed"]
        self.visits, self.restarts = counted["visits"], counted["restarts"]
        self.running: set[str] = set()
        self.resting: deque[str] = deque()
        self.arriving: set[str] = set()   # started and not yet recognised: nobody else opens a page there
        self.faces: dict[str, dict] = record.faces
        self.took = {"stop_seconds": 0.0, "start_seconds": 0.0}   # the last profile that stopped, and that started
        self.random = random.Random(7 + record.leg)   # the same walk every time
        self.stopping = threading.Event()
        self.broken_off = False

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
            self.record.keep()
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
            self.stopping.wait(self.settings.pause_seconds)

    def restart(self) -> None:
        while self.going_on():
            self.stopping.wait(self.settings.restart_seconds)
            if self.running and self.going_on():
                profile = self.random.choice(sorted(self.running))
                self.attempt(self.change_over, profile)

    def change_over(self, leaving: str) -> None:
        """One profile stops and the one that has rested longest starts: the same one when all of them run."""
        begun = time.monotonic()
        self.browser.call("profiles.stop", profile=leaving)
        if not self.wait_for(leaving, False):
            raise RuntimeError(f"{leaving} did not stop")
        self.took["stop_seconds"] = round(time.monotonic() - begun, 1)
        self.resting.append(leaving)
        begun = time.monotonic()
        self.start(self.resting.popleft())
        self.took["start_seconds"] = round(time.monotonic() - begun, 1)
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
        entry = {"leg": self.record.leg, "seconds": round(time.monotonic() - begun), "running": len(self.running),
                 "service_bytes": usage.service.private_bytes, "service_handles": usage.service.handles,
                 "engine_bytes": usage.engine.private_bytes, "engine_handles": usage.engine.handles,
                 "engine_processes": usage.engine.processes, "free_percent": free_memory_percent(),
                 "met": len(self.faces)} | self.took | {name: getattr(self, name) for name in COUNTED}
        self.record.add(entry)
        if entry["free_percent"] < LEAST_FREE:
            print(f"only {entry['free_percent']} % of the memory is free: the run ends", flush=True)
            self.stopping.set()
        if self.record.asked_to_stop():
            print("asked to stop: --go-on continues this run", flush=True)
            self.broken_off = True
            self.stopping.set()

    def gather(self) -> None:
        """The profiles of the run: those of its earlier legs, then those still missing."""
        there = [profile["id"] for profile in self.browser.call("profiles.list")["profiles"]]
        lost = self.faces.keys() - set(there)
        if lost:
            self.changed += len(lost)
            print(f"profiles that are gone: {sorted(lost)}", flush=True)
            for profile in lost:
                del self.faces[profile]
        self.resting.extend(there)
        self.resting.extend(self.browser.create(f"soak-{number}")
                            for number in range(len(there), self.settings.profiles))

    def go(self) -> None:
        threading.Thread(target=self.follow_states, daemon=True).start()
        self.gather()
        for _ in range(min(self.settings.at_once, self.settings.profiles)):
            if self.going_on():
                self.attempt(self.start, self.resting.popleft())
        work = [threading.Thread(target=target) for target in (self.browse, self.restart)]
        for thread in work:
            thread.start()
        begun = time.monotonic() - self.record.done
        while self.going_on():
            self.sample(begun)
            self.stopping.wait(self.settings.sample_seconds)
        self.stopping.set()
        for thread in work:
            thread.join(600)


def settled(samples: list[dict]) -> list[dict]:
    """The samples after the caches filled; all of a run too short for that."""
    begun = samples[0]["seconds"] if samples else 0
    return [sample for sample in samples if sample["seconds"] >= begun + WARM_UP] or samples


def legs(samples: list[dict]) -> list[list[dict]]:
    """The settled samples of each part of the run that is long enough to judge (each has a service of its own); the
    longest one of a run without such a part."""
    parts = [[sample for sample in samples if sample["leg"] == leg]
             for leg in sorted({sample["leg"] for sample in samples})]
    lengths = [part[-1]["seconds"] - part[0]["seconds"] for part in parts]
    return [settled(part) for part, length in zip(parts, lengths) if length >= min(LONG_LEG, max(lengths))]


def extra(parser) -> None:
    parser.add_argument("--hours", type=float, default=24)
    parser.add_argument("--profiles", type=int, default=50)
    parser.add_argument("--at-once", type=int, default=50, help="how many of them run at the same time")
    parser.add_argument("--sample-seconds", type=float, default=60)
    parser.add_argument("--restart-seconds", type=float, default=60, help="how often one profile stops and starts")
    parser.add_argument("--pause-seconds", type=float, default=0.5, help="between two rounds of four pages")
    parser.add_argument("--go-on", action="store_true", help="continue the run in --out that broke off")


def main() -> int:
    settings = options.read(__file__, __doc__, extra)
    record = Record(settings.out, settings.go_on)
    with Site(record.port) as site, Browser(settings, keep=settings.go_on) as browser:
        record.port = site.port
        run = Run(settings, browser, site, record)
        run.go()
        engines = [process for process in descendants(browser.service.process.pid, snapshot())
                   if process.name == settings.exe.name]
    orphans, seconds = outlasting(engines)
    result = summary.long_run(legs(record.samples), run.crashes, len(orphans), run.changed)
    looks = {json.dumps(face | {"mark": ""}, sort_keys=True) for face in run.faces.values()}
    result |= {"engine": settings.version, "profiles": settings.profiles, "at once": settings.at_once,
               "met": len(run.faces), "different looks": len(looks), "visits": run.visits,
               "restarts": run.restarts, "errors": run.errors, "samples": len(record.samples), "legs": record.leg + 1,
               "last process gone after": seconds, "broken off": run.broken_off}
    (settings.out / "soak.json").write_text(json.dumps(result, indent=1), encoding="utf-8", newline="\n")
    print(json.dumps(result, indent=1))
    return BROKEN_OFF if run.broken_off else 1 if result["faults"] else 0


if __name__ == "__main__":
    sys.exit(main())
