"""The long run's turns: who stops, who starts, and whether a profile that comes back is the same one."""

from __future__ import annotations

from types import SimpleNamespace

import soak


class Engines:
    """A browser whose profiles start and stop at once; `marks` is what their sites keep."""

    def __init__(self):
        self.run, self.marks, self.canvas = None, {}, "a"

    def call(self, method: str, profile: str, **_: object) -> None:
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


def a_run(*profiles: str, at_once: int) -> tuple[soak.Run, Engines]:
    engines = Engines()
    settings = SimpleNamespace(hours=1, profiles=len(profiles), at_once=at_once)
    run = engines.run = soak.Run(settings, engines, SimpleNamespace(url=lambda path: path))
    run.resting.extend(profiles)
    for _ in range(at_once):
        run.start(run.resting.popleft())
    return run, engines


def test_the_one_that_rested_longest_starts():
    run, _ = a_run("a", "b", "c", "d", at_once=2)
    run.change_over("b")
    assert run.running == {"a", "c"} and list(run.resting) == ["d", "b"]


def test_a_profile_starts_again_when_all_of_them_run():
    run, _ = a_run("a", "b", at_once=2)
    run.change_over("a")
    assert run.running == {"a", "b"} and not run.resting and run.restarts == 1 and run.changed == 0


def test_lost_data_and_other_looks_are_counted():
    run, engines = a_run("a", "b", at_once=2)
    engines.marks.clear()
    run.change_over("a")
    engines.canvas = "b"
    run.change_over("b")
    assert run.changed == 2 and not run.arriving
