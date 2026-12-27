"""The long run's turns: who stops, who starts, and whether a profile that comes back is the same one."""

from __future__ import annotations

from pathlib import Path
from types import SimpleNamespace

import soak
from browser import Browser
from record import Record


class Engines:
    """A browser whose profiles start and stop at once; `marks` is what their sites keep."""

    def __init__(self, there: tuple[str, ...] = ()):
        self.run, self.marks, self.canvas, self.there = None, {}, "a", there

    def create(self, name: str) -> str:
        return name

    def profiles(self) -> list[str]:
        return list(self.there)

    def call(self, method: str, profile: str = "", **_: object) -> dict | None:
        if method == "profiles.start":
            self.run.running.add(profile)
        if method == "profiles.stop":
            self.run.running.discard(profile)

    def evaluate(self, profile: str, expression: str):
        if expression == soak.LOOKS:
            return {"canvas": self.canvas}
        if "=" in expression:
            self.marks[profile] = profile
        return self.marks.get(profile)


def a_run(folder: Path, *profiles: str, at_once: int) -> tuple[soak.Run, Engines]:
    engines = Engines()
    settings = SimpleNamespace(hours=1, profiles=len(profiles), at_once=at_once)
    run = engines.run = soak.Run(settings, engines, SimpleNamespace(url=lambda path: path), Record(folder, False))
    run.resting.extend(profiles)
    for _ in range(at_once):
        run.start(run.resting.popleft())
    return run, engines


def test_the_one_that_rested_longest_starts(tmp_path):
    run, _ = a_run(tmp_path, "a", "b", "c", "d", at_once=2)
    run.change_over("b")
    assert run.running == {"a", "c"} and list(run.resting) == ["d", "b"]


def test_a_profile_starts_again_when_all_of_them_run(tmp_path):
    run, _ = a_run(tmp_path, "a", "b", at_once=2)
    run.change_over("a")
    assert run.running == {"a", "b"} and not run.resting and run.restarts == 1 and run.changed == 0


def test_lost_data_and_other_looks_are_counted(tmp_path):
    run, engines = a_run(tmp_path, "a", "b", at_once=2)
    engines.marks.clear()
    run.change_over("a")
    engines.canvas = "b"
    run.change_over("b")
    assert run.changed == 2 and not run.arriving


def sample(leg: int, seconds: int, **counted: int) -> dict:
    return {"leg": leg, "seconds": seconds, "visits": 0, "restarts": 0, "errors": 0, "crashes": 0, "changed": 0} | counted


def test_a_run_that_broke_off_goes_on(tmp_path):
    run, _ = a_run(tmp_path, "a", "b", at_once=2)
    run.record.port = 5000
    run.record.keep()
    run.record.add(sample(0, 1200, visits=7, crashes=1))
    with open(tmp_path / "samples.jsonl", "a", encoding="utf-8") as out:
        out.write('{"leg": 0, "sec')   # the power went
    (tmp_path / "stop").touch()
    record = Record(tmp_path, True)
    assert (record.port, record.leg, record.done, len(record.samples)) == (5000, 1, 1200, 1)
    assert not record.asked_to_stop()
    record.add(sample(1, 1260))
    assert len(record.whole_samples()) == 2
    record.samples.pop()
    settings = SimpleNamespace(hours=1, profiles=3, at_once=2)
    again = soak.Run(settings, Engines(there=("b",)), run.site, record)
    again.gather()
    assert (again.visits, again.crashes) == (7, 1)
    assert list(again.resting) == ["b", "soak-1", "soak-2"]
    assert again.changed == 1 and list(again.faces) == ["b"]   # "a" is gone


def test_another_run_in_the_folder_starts_afresh(tmp_path):
    Record(tmp_path, False).add(sample(0, 60))
    assert Record(tmp_path, False).samples == [] and not (tmp_path / "samples.jsonl").exists()


def test_every_long_part_of_a_run_is_judged_after_its_warm_up():
    first = [sample(0, seconds) for seconds in range(0, 7200, 600)]
    short = [sample(1, seconds) for seconds in (7200, 7800)]
    last = [sample(2, seconds) for seconds in range(7800, 14400, 600)]
    assert soak.legs(first + short + last) == [first[1:], last[1:]]
    assert soak.legs(short) == [short[1:]] and soak.legs([]) == []


def test_a_run_of_more_than_a_page_of_profiles_goes_on_with_all_of_them():
    asked = {}
    browser = SimpleNamespace(call=lambda method, **params: asked.update(params) or {"profiles": [{"id": "a"}]})
    assert Browser.profiles(browser) == ["a"] and asked == {"limit": 1000}
