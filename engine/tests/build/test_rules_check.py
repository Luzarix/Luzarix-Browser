"""Pure parts of the check of request rules (WU-B5-05)."""

from __future__ import annotations

import copy

import rules_check

SENT = {"accept-language": "en-US", "user-agent": "x"}
SEEN = {
    "before": {"blocked": SENT, "changed": SENT, "plain": SENT}, "count": 2,
    "ruled": {"blocked": "failed", "changed": {"user-agent": "x", "x-rule": "one"}, "plain": SENT},
    "logged": {"url": "http://127.0.0.1/blocked.json", "error": "ERR_BLOCKED_BY_CLIENT"},
    "sockets": [{"path": "/changed-socket", "rule": "one"}], "page": "one",
    "refused": dict.fromkeys(rules_check.WRONG, "invalid_params"), "none": 0,
    "after": {"blocked": SENT, "changed": SENT, "plain": SENT},
}


def test_rules_that_are_kept_pass():
    assert rules_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = copy.deepcopy(SEEN)
    seen["ruled"] = {"blocked": SENT, "changed": SENT, "plain": "failed"}
    seen["logged"] = None
    seen["sockets"] = []
    assert rules_check.failures(seen) == [
        "a blocked request fails", "a blocked request is logged", "a header is set", "a header is removed",
        "other requests stay", "web sockets keep to the rules"]
