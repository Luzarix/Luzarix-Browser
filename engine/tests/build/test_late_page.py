"""A page that missed its time: late, hung, or loaded without its wait noticing."""

from __future__ import annotations

import late_page
import pytest

URL = "chrome://one/"


class Engine:
    """An engine whose tab loads for `rounds` looks and says `load` (ms, 0: not yet) about itself."""

    def __init__(self, rounds: int, load: int = 0, url: str = URL):
        self.rounds, self.load, self.url = rounds, load, url

    def ask(self, method: str, **params):
        if method == "script.evaluate":
            assert params["page"] == "tab"
            return {"value": {"load": self.load, "ready": "interactive"}}
        self.rounds -= 1
        return {"pages": [{"id": "other", "url": "about:blank", "loading": False},
                          {"id": "tab", "url": self.url, "loading": self.rounds >= 0}]}


@pytest.fixture(autouse=True)
def quick(monkeypatch):
    monkeypatch.setattr(late_page, "LOOK", 0.01)


def test_a_page_that_loads_after_all_is_late_and_no_failure():
    late = late_page.look_after(Engine(rounds=3).ask, URL, waited=10, more=5)
    assert late.problem is None and late.tab == "tab" and 10 <= late.seconds < 11


def test_a_page_whose_load_came_with_the_end_of_the_wait_is_late():
    assert late_page.look_after(Engine(rounds=0, load=9900).ask, URL, waited=10, more=5).problem is None


def test_a_page_that_hangs_is_named_with_what_it_waits_for():
    late = late_page.look_after(Engine(rounds=10**6).ask, URL, waited=10, more=0.05)
    assert late.problem.startswith("it has not loaded after 10 s: {'load': 0, 'ready': 'interactive'}")


def test_a_wait_that_missed_the_load_is_a_failure_of_its_own():
    late = late_page.look_after(Engine(rounds=0, load=400).ask, URL, waited=10, more=5)
    assert late.problem == "its load came after 400 ms, but the wait for it did not end"


def test_a_page_without_a_tab_is_a_failure():
    late = late_page.look_after(Engine(rounds=0, url="chrome://two/").ask, URL, waited=10, more=5)
    assert late.problem and late.tab is None
