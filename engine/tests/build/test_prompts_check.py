"""Pure parts of the check of dialogs and permission prompts (WU-B4-02)."""

from __future__ import annotations

import copy

import prompts_check as check

SITE = "http://127.0.0.1:5000"
WAITS = "navigation_failed: the page asks whether to go on (dialogs.answer)"


def permission(name: str) -> dict:
    return {"kind": "permission", "message": "Know your location", "origin": SITE, "permissions": [name]}


SEEN = {
    "site": SITE,
    "confirm": {"kind": "confirm", "message": "Sure?"}, "refuse": {"kind": "confirm", "message": "Sure again?"},
    "prompt": {"kind": "prompt", "message": "Your name?", "default_text": "Ann"},
    "geolocation": permission("geolocation"), "midi": permission("midi"), "asked twice": None, "before": "prompt",
    "answers": {"confirm": True, "refuse": False, "prompt": "Eve", "midi": "NotAllowedError",
                "cancelled": 401, "entered": 200}, "after": "granted",
    "login": {"kind": "login", "message": "Sign in", "origin": SITE}, "login again": "login",
    "login after a wrong one": "login",
    "nothing open": "not_found",
    "plain": WAITS, "plain again": WAITS, "plain is blank": True, "plain refused": True,
    "plain is told": {"kind": "insecure_site", "message": "No secure connection", "origin": "http://plain.example.com"},
    "plain is told again": "insecure_site", "plain opened": True,
    "plain known": {"status": 200, "says": ["plain", True]},
}


def test_told_and_answered_dialogs_pass():
    assert check.failures(SEEN) == []


def test_each_fault_is_named():
    seen = copy.deepcopy(SEEN)
    seen["midi"] = {}
    seen["asked twice"] = seen["geolocation"]
    seen["answers"]["confirm"] = False
    seen["after"] = "prompt"
    seen["login after a wrong one"] = None
    seen["plain is told"] = {}
    seen["plain"] = seen["plain known"]
    seen["plain refused"] = False
    seen["plain opened"] = False
    assert check.failures(seen) == ["a request for MIDI is told", "a login is told each time", "a request is told once",
                                    "the page gets the answers", "the location is allowed",
                                    "a site without HTTPS is told", "the call says what waits",
                                    "no goes back, and it is asked again", "yes opens it, for the profile too"]
