"""A page that has not loaded in time: does it only come late (a busy computer), or does it hang? It is asked what it
waits for and gets more time. A question of the page that the browser drops leaves it loading for ever; a wait of ours
that misses the page's `load` leaves the caller waiting though the page is there.
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field
from typing import Callable

# When its `load` came, and the files its document names that have not come yet.
STATE = """(() => {
  const [navigation] = performance.getEntriesByType("navigation");
  const files = performance.getEntriesByType("resource");
  const came = new Set(files.map((one) => one.name));
  const named = [...document.querySelectorAll("script[src], link[rel=stylesheet][href], img[src], iframe[src]")];
  return {ready: document.readyState, now: Math.round(performance.now()),
          load: Math.round(navigation?.loadEventStart ?? 0), files: files.length,
          last_file: Math.round(Math.max(0, ...files.map((one) => one.responseEnd))),
          missing: named.map((one) => one.src || one.href).filter((url) => !came.has(url)).slice(0, 10)};
})()"""
LOOK = 0.2
# A `load` this close to the end of the wait came too late for it; an earlier one was missed.
CLOSE_MS = 1500


@dataclass
class Late:
    """What came of a page that missed its time: `problem` is None when it loaded after all."""

    problem: str | None
    seconds: float = 0.0
    state: dict = field(default_factory=dict)
    tab: str | None = None


def tab_of(tabs: list[dict], url: str) -> dict | None:
    return next((tab for tab in tabs if tab["url"].rstrip("/") == url.rstrip("/")), None)


def look_after(ask: Callable, url: str, waited: float, more: float) -> Late:
    """The page `url`, whose load has been waited for in vain for `waited` seconds, gets `more` seconds. `ask` calls the
    engine (`pages.list`, `script.evaluate`)."""
    begun = time.monotonic()
    tab = tab_of(ask("pages.list")["pages"], url)
    if tab is None:
        return Late("the page did not load in time, and no tab shows its address")
    state = ask("script.evaluate", page=tab["id"], expression=STATE, world="main").get("value") or {}
    missed = state.get("load") and state["load"] < waited * 1000 - CLOSE_MS
    if missed:
        problem = f"its load came after {state['load']} ms, but the wait for it did not end"
        return Late(problem, waited, state, tab["id"])
    while tab and tab["loading"]:
        if time.monotonic() - begun > more:
            return Late(f"it has not loaded after {waited + more:.0f} s: {state}", waited + more, state, tab["id"])
        time.sleep(LOOK)
        tab = tab_of(ask("pages.list")["pages"], url)
    return Late(None, round(waited + time.monotonic() - begun, 1), state, tab and tab["id"])
