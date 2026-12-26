"""`names_check.py`: what it accepts and what it names."""

import names_check as check

SITE = "0123456789ab.test"


def seen() -> dict:
    return {"site": SITE, "seconds": 0.4, "problem": None, "page": [SITE], "resolver": "127.0.0.1:5001",
            "pages_at": "127.0.0.1:5002", "log": [],
            "asked": {"proxy": ["127.0.0.1:5001", "127.0.0.1:5001", "127.0.0.1:5002"],
                      "resolver": [f"{SITE} A", f"{SITE} HTTPS"], "udp_refused": 1, "system_resolver": False}}


def failures(**changed) -> list[str]:
    run = seen()
    run["asked"] = {**run["asked"], **changed.pop("asked", {})}
    return [name for name, passed in check.judged({**run, **changed}).items() if not passed]


def test_a_name_resolved_behind_the_proxy_passes():
    assert not failures()


def test_a_query_sent_as_a_datagram_fails_though_the_page_loads():
    asked = {"proxy": ["udp 127.0.0.1:5003", "127.0.0.1:5001", "127.0.0.1:5002"]}
    assert failures(asked=asked) == ["the proxy saw tunnels to the resolver and to the page, no datagram"]


def test_a_name_asked_of_this_computer_fails():
    only = ["this computer's resolver never heard the name"]
    assert failures(asked={"system_resolver": True}) == only
    assert failures(log=[f"refused the system resolver for {SITE}"]) == only


def test_a_name_the_gateway_resolved_for_a_slow_computer_passes():
    assert not failures(log=[f"resolved {SITE} through the gateway"])


def test_a_page_that_never_came_fails():
    assert "the page opened by its name loads" in failures(page=[], seconds=3.2, problem="navigation_failed")


def test_a_computer_that_keeps_no_names_leaves_the_engines_log():
    assert not failures(asked={"system_resolver": None})
    assert failures(asked={"system_resolver": None}, log=[f"refused the system resolver for {SITE}"])
