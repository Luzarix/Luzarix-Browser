"""`background_check.py`: what it accepts and what it names."""

import background_check as check


def seen() -> dict:
    silent = {"names": [], "targets": []}
    return {"idle": silent, "busy": silent, "push": {"names": [check.PUSH_SERVICE, check.PUSH_LINE], "targets": [], "address": check.PUSH_ADDRESS + "one"},
            "page": ["the page ran"], "asked": [check.BAD_SITE, check.SITE], "paths": ["/", "/setup.exe", "/signed"]}


def test_silence_passes():
    assert all(check.judged(seen()).values())


def test_a_foreign_name_of_an_idle_profile_is_a_failure():
    run = {**seen(), "idle": {"names": ["update.example.com"], "targets": []}}
    assert [name for name, passed in check.judged(run).items() if not passed] == ["an idle profile asks for nothing"]


def test_a_page_that_did_not_run_proves_nothing():
    assert not check.judged({**seen(), "page": []})["the page did its part"]


def test_a_push_service_that_is_never_asked_is_a_failure():
    run = {**seen(), "push": {**seen()["push"], "names": []}}
    assert [name for name, passed in check.judged(run).items() if not passed] == [
        "a push subscription asks for the push service only"]


def test_an_address_of_the_test_server_is_a_failure():
    run = {**seen(), "push": {**seen()["push"], "address": "https://jmt17.google.com/fcm/send/one"}}
    assert [name for name, passed in check.judged(run).items() if not passed] == [
        "a subscription has the address every stable Chrome gets"]
