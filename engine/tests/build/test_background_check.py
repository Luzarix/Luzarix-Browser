"""`background_check.py`: what it accepts and what it names."""

import background_check as check


def seen() -> dict:
    silent = {"names": [], "targets": []}
    return {"idle": silent, "busy": silent, "page": [{"push": "AbortError"}], "asked": [check.BAD_SITE, check.SITE],
            "paths": ["/", "/setup.exe", "/signed", "/worker.js"]}


def test_silence_passes():
    assert all(check.judged(seen()).values())


def test_a_foreign_name_of_an_idle_profile_is_a_failure():
    run = {**seen(), "idle": {"names": ["update.example.com"], "targets": []}}
    assert [name for name, passed in check.judged(run).items() if not passed] == ["an idle profile asks for nothing"]


def test_a_page_that_did_not_run_proves_nothing():
    assert not check.judged({**seen(), "page": []})["the page did its part"]
