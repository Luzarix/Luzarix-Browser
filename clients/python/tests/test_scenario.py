"""The documented scenario against a real service: create, start, open a page, take a tracer snapshot, stop."""

from __future__ import annotations

import pytest

from luzarix_browser import Conflict, InvalidParams, NotFound


def test_hello_names_the_version_and_the_methods(client):
    assert client.hello["version"] == "1.0"
    assert {"profiles.create", "tracer.snapshot"} <= set(client.hello["methods"])


def test_create_start_open_snapshot_stop(client):
    created = client.profiles.create(meta={"name": "Scenario"})
    assert created["profile"]["name"] == "Scenario"
    client.profiles.start(profile="Scenario")
    running = client.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=60)
    assert running.params["id"] == created["profile"]["id"]
    page = client.pages.open(profile="Scenario", url="https://example.com/login")
    assert page["url"] == "https://example.com/login"
    snapshot = client.tracer.snapshot(profile="Scenario")
    assert snapshot["model"]["url"] == "https://example.com/login"
    stopped = client.profiles.stop(profile="Scenario")
    assert stopped["profile"]["name"] == "Scenario"
    client.profiles.delete(profile="Scenario")


def test_errors_are_typed_by_kind(client):
    with pytest.raises(NotFound) as missing:
        client.profiles.get(profile="there-is-no-such-profile")
    assert missing.value.kind == "not_found" and not missing.value.retryable
    client.profiles.create(meta={"name": "Twice"})
    with pytest.raises(Conflict):
        client.profiles.create(meta={"name": "Twice"})
    with pytest.raises(InvalidParams) as wrong:
        client.profiles.create(meta={"name": "Wrong"}, no_such_member=1)
    assert wrong.value.kind == "invalid_params"
    client.profiles.delete(profile="Twice")


def test_unknown_methods_fail_before_the_service_is_asked(client):
    with pytest.raises(AttributeError, match="no method or group"):
        client.profiles.start_everything
    assert "profiles" in dir(client) and "start" in dir(client.profiles)


def test_call_by_name_reaches_methods_outside_the_table(client):
    assert client.call("service.info")["version"]
