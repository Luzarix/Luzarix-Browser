"""`worker_requests_check.py`: what the check accepts and what it names, on a recorded shape of a good run."""

import copy

import worker_requests_check as check

SITE = "http://127.0.0.1:5000"


def event(kind: str | None, path: str) -> dict:
    told = {"url": SITE + path, "status": 200}
    if kind in (None, "dedicated"):
        told["page"] = "p1"
    if kind:
        told["worker"] = {"kind": kind, "url": f"{SITE}/{kind}.js"}
    return told


def good() -> dict:
    events = {"?page": [event(None, "/data.json?page")], "?silent": []}
    for kind in check.KINDS:
        events[f"?{kind}"] = [event(kind, f"/data.json?{kind}")]
        events[f"/{kind}.js"] = [event(kind, f"/{kind}.js")]
        events[f"?again-{kind}"] = [event(kind, f"/data.json?again-{kind}")]
    got = {"blocked": "failed", "changed": {"rule": "one"}, "plain": {"rule": None}}
    return {"log": {"asked": {kind: {"rule": None} for kind in check.KINDS}, "events": events},
            "rules": {"count": 2, "got": {kind: dict(got) for kind in check.KINDS},
                      "sockets": sorted([f"/changed-{kind}", "one"] for kind in check.KINDS)}}


def test_a_good_run_has_no_failures():
    assert check.failures(good(), SITE) == []


def test_a_worker_missing_from_the_log_is_named():
    seen = good()
    seen["log"]["events"]["?service"] = []
    assert check.failures(seen, SITE) == ["a request of a service worker is told once, as its"]


def test_a_request_told_twice_or_as_the_pages_is_a_failure():
    seen = good()
    twice = seen["log"]["events"]["?dedicated"]
    seen["log"]["events"]["?dedicated"] = twice + [event(None, "/data.json?dedicated")]
    seen["log"]["events"]["?shared"] = [{**event("shared", "/data.json?shared"), "page": "p1"}]
    assert check.failures(seen, SITE) == ["a request of a dedicated worker is told once, as its",
                                          "a request of a shared worker is told once, as its"]


def test_a_worker_past_the_rules_is_named():
    seen = copy.deepcopy(good())
    seen["rules"]["got"]["service"]["blocked"] = {"rule": None}
    seen["rules"]["sockets"].append(["/blocked-service", None])
    assert check.failures(seen, SITE) == ["a service worker keeps to the rules",
                                          "web sockets of workers keep to the rules"]
