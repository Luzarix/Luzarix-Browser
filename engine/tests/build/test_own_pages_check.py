"""Pure parts of the check of the browser's own pages."""

from __future__ import annotations

from pathlib import Path

import own_pages_check as check

PAGES = [f"chrome://page-{number}/" for number in range(check.FEWEST)]


def test_pages_that_open_pass():
    assert check.failures(PAGES, {}, [], []) == []


def test_a_page_that_ends_the_engine_is_named():
    gone = {"chrome://version/": "the engine is gone"}
    assert check.failures(PAGES, gone, [], []) == ["chrome://version/: the engine is gone"]


def test_pages_chrome_does_not_open_either_are_no_failure():
    assert check.failures(PAGES, {"chrome://dino/": "net::ERR_INTERNET_DISCONNECTED"}, [], []) == []


def test_a_short_list_and_other_profiles_are_named():
    assert check.failures(PAGES[1:], {}, [], []) == ["the engine names 59 pages only"]
    assert check.failures(PAGES[:1], {}, [], [], every=False) == []
    assert check.failures(PAGES, {}, ["Default", "isGuestModeEnabled"], []) == [
        "profiles besides the context's: Default, isGuestModeEnabled"]


def test_the_register_holds_the_contexts_profile_alone():
    own, start = str(Path("run-profile") / "Default"), str(Path("host") / "Default")
    assert check.besides([own], Path("run-profile")) == []
    assert check.besides([own, start], Path("run-profile")) == [start]
    assert check.besides([start], Path("run-profile")) == ["the context's profile is missing", start]


def test_a_search_that_is_not_chromes_is_named():
    assert check.failures(PAGES, {}, [], ["a new tab is about:blank"]) == ["a new tab is about:blank"]


class Tabs(check.Browser):
    """A browser whose tabs load as `endless` and `refused` say."""

    def __init__(self, endless: str, refused: str):
        super().__init__(Path("chrome.exe"), route=None)
        self.endless, self.refused, self.open = endless, refused, set()

    def ask(self, method: str, **params):
        if method == "pages.open":
            if params["url"] == self.refused:
                raise OSError("refused")
            self.open.add(params["url"])
            return {"id": params["url"]}
        if method == "pages.close":
            self.open.remove(params["page"])
        return {"pages": [{"id": url, "loading": url == self.endless} for url in self.open]}


def test_a_page_that_is_late_is_told_and_one_that_hangs_fails(monkeypatch):
    class Slow(Tabs):
        def ask(self, method: str, **params):
            if method == "pages.open" and params["url"] in ("chrome://late/", "chrome://hung/"):
                raise check.EngineError("timeout", "the page did not load in time")
            return super().ask(method, **params)

    problems = {"chrome://late/": None, "chrome://hung/": "it has not loaded after 40 s"}
    monkeypatch.setattr(check.late_page, "look_after",
                        lambda ask, url, waited, more: check.late_page.Late(problems[url], 12.5))
    monkeypatch.setattr(check, "AFTER_LOAD", 0)
    tabs = Slow(endless="", refused="")
    tabs.host = type("Host", (), {"tell_stall": lambda self, url: None})()
    assert tabs.opened_and_closed([*problems, "chrome://one/"]) == {**problems, "chrome://one/": None}
    assert tabs.late["chrome://late/"]["seconds"] == 12.5 and set(tabs.late) == set(problems)


def test_a_page_that_loads_for_ever_is_named_and_closed(monkeypatch):
    monkeypatch.setattr(check, "SETTLED", 0.1)
    monkeypatch.setattr(check, "AFTER_LOAD", 0)
    tabs = Tabs(endless="chrome://one/", refused="chrome://two/")
    assert tabs.opened_and_closed(["chrome://one/", "chrome://two/", "chrome://three/"]) == {
        "chrome://one/": check.ENDLESS, "chrome://two/": "refused", "chrome://three/": None}
    assert not tabs.open
