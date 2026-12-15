"""The asyncio client, pipelined calls, the endpoint of the current user and starting the service on demand."""

from __future__ import annotations

import asyncio
import subprocess
import sys
import time

import pytest
from conftest import Service, binaries

from luzarix_browser import AsyncClient, ConnectionClosed, ServiceUnavailable, endpoint


def test_the_async_client_runs_the_scenario_and_pipelines_calls(service):
    async def scenario():
        client = await AsyncClient.connect(client="python-tests-async/1.0", events=["profile.*"],
                                           start_service=False, endpoint=service.endpoint)
        async with client:
            created = await client.profiles.create(meta={"name": "Async"})
            listings = await asyncio.gather(*(client.profiles.list() for _ in range(20)))
            assert all(any(row["name"] == "Async" for row in listing["profiles"]) for listing in listings)
            await client.profiles.start(profile="Async")
            running = await client.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=60)
            assert running.params["id"] == created["profile"]["id"]
            await client.profiles.stop(profile="Async")
            await client.profiles.delete(profile="Async")

    asyncio.run(scenario())


def test_a_closed_connection_refuses_further_calls(service):
    client = service.connect(events=["profile.*"])
    client.close()
    with pytest.raises(ConnectionClosed):
        client.call("service.info")


def test_no_service_and_no_start_is_service_unavailable(tmp_path):
    nobody = r"\\.\pipe\lb-python-nobody-listens" if sys.platform == "win32" else str(tmp_path / "nobody.sock")
    with pytest.raises(ServiceUnavailable):
        asyncio.run(AsyncClient.connect(endpoint=nobody, start_service=False))


@pytest.mark.skipif(sys.platform != "win32", reason="the per-user pipe name is Windows")
def test_the_default_endpoint_names_the_current_user(monkeypatch):
    monkeypatch.delenv(endpoint.ENDPOINT_VARIABLE, raising=False)
    shown = subprocess.run(["whoami", "/user", "/fo", "csv", "/nh"], capture_output=True, text=True).stdout
    sid = shown.strip().split(",")[1].strip('"')
    assert endpoint.api_endpoint() == rf"\\.\pipe\luzarix-browser-{sid}"


def test_the_environment_names_another_endpoint(monkeypatch):
    monkeypatch.setenv(endpoint.ENDPOINT_VARIABLE, "somewhere")
    assert endpoint.api_endpoint() == "somewhere"


def test_a_client_starts_the_service_when_none_runs(tmp_path, monkeypatch):
    built = binaries()
    if built is None:
        pytest.skip("lbd and lb-fake-engine are not built")
    environment = Service(tmp_path, *built)
    for name, value in environment.variables.items():
        monkeypatch.setenv(name, value)
    hello = asyncio.run(_start_and_shut_down(environment.endpoint))
    assert hello["version"] == "1.0"
    pid_file = tmp_path / "lbd.pid"
    for _ in range(100):
        if not pid_file.exists():
            break
        time.sleep(0.1)
    assert not pid_file.exists(), "the service ended after its shutdown"


async def _start_and_shut_down(address: str) -> dict:
    client = await AsyncClient.connect(client="python-tests-start/1.0", endpoint=address)
    async with client:
        assert (await client.service.info())["version"]
        await client.service.shutdown(stop_profiles=True)
        return client.hello
