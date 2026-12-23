"""Pure parts of the check of DevTools clients (WU-B7-07)."""

from __future__ import annotations

import copy

import cdp_check

SIGNS = {"webdriver": False, "cores": 8, "agent": "Chrome", "names": []}
UNSEEN = {"silent": True, "read": "own", "formatted": 1, "sprung": []}
SEEN = {
    "alone": UNSEEN, "signs": SIGNS, "version": {"protocolVersion": "1.3"}, "listened": UNSEEN,
    "signs listened": SIGNS, "logged": ["Error: first\n    at traps (http://x/:1:1)"], "long": cdp_check.LONG,
    "long answer": cdp_check.LONG, "tab": SIGNS, "tab is told": True, "own context": SIGNS,
    "open twice": "invalid_state", "closed": "not_found",
}


def test_an_unseen_client_passes():
    assert cdp_check.failures(SEEN) == []


def test_each_trace_is_named():
    seen = copy.deepcopy(SEEN)
    seen["listened"] = {**UNSEEN, "silent": False, "sprung": ["a getter of an error"]}
    seen["signs listened"]["webdriver"] = True
    seen["tab"] = {**SIGNS, "cores": 12}
    seen["own context"] = None
    assert cdp_check.failures(seen) == [
        "the page sees no client that listens", "the page has no sign of automation", "a new tab is the profile's",
        "a new context has the device model"]
