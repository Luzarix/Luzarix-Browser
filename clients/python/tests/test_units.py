"""Parts that need no service: the error table, the groups and the generated method table."""

from __future__ import annotations

import asyncio
import keyword
import subprocess
import sys
from pathlib import Path
from types import SimpleNamespace

import pytest

from luzarix_browser import errors, types
from luzarix_browser._methods import METHODS
from luzarix_browser.connection import Connection
from luzarix_browser.groups import Group
from luzarix_browser.launch import lbd_path

TOOLS = Path(__file__).resolve().parents[1] / "tools"


def test_every_error_kind_of_the_api_has_its_class():
    wanted = {"parse_error", "invalid_request", "method_not_found", "invalid_params", "internal_error",
              "invalid_state", "not_supported", "busy", "not_found", "engine_unavailable", "timeout", "resource",
              "incompatible", "conflict", "force_required", "proxy_failed", "validation_failed", "transfer_rejected",
              "navigation_failed", "not_actionable", "unauthorized"}
    assert set(errors.BY_KIND) == wanted
    assert all(cls.kind == kind and issubclass(cls, errors.ApiError) for kind, cls in errors.BY_KIND.items())


def test_an_error_object_becomes_the_exception_of_its_kind():
    error = errors.from_error_object({"code": -32009, "message": "name taken",
                                      "data": {"kind": "conflict", "retryable": False, "detail": "name"}})
    assert isinstance(error, errors.Conflict) and error.detail == "name" and not error.retryable
    busy = errors.from_error_object({"code": -32003, "message": "busy", "data": {"kind": "busy", "retryable": True}})
    assert isinstance(busy, errors.Busy) and busy.retryable


def test_an_unknown_kind_is_a_plain_api_error_that_keeps_its_kind():
    error = errors.from_error_object({"code": -32100, "message": "later", "data": {"kind": "from_the_future"}})
    assert type(error) is errors.ApiError and error.kind == "from_the_future"


def test_groups_nest_and_call_the_invoker_with_the_method_name():
    calls = []
    group = Group(lambda method, params: calls.append((method, params)) or method)
    assert group.profiles.start(profile="A") == "profiles.start"
    assert group.service.settings.get() == "service.settings.get"
    assert group.automation.cdp.enable(profile="A") == "automation.cdp.enable"
    assert calls[0] == ("profiles.start", {"profile": "A"})
    with pytest.raises(AttributeError):
        group.profiles.no_such_method
    assert "profiles" in dir(group) and "settings" in dir(group.service)


def test_the_method_table_is_the_one_of_the_schema():
    done = subprocess.run([sys.executable, str(TOOLS / "generate_methods.py"), "--check"], capture_output=True,
                          text=True)
    assert done.returncode == 0, done.stdout


def test_the_generated_files_are_current_and_every_method_is_typed():
    checked = subprocess.run([sys.executable, str(TOOLS / "generate_methods.py"), "--check"], capture_output=True)
    assert checked.returncode == 0, checked.stdout
    for api in (types.SyncApi, types.AsyncApi):
        for method in METHODS:
            *path, last = method.split(".")
            group: type = api
            for part in path:
                group = getattr(types, group.__annotations__[part].strip('"\''))
            assert keyword.iskeyword(last) or hasattr(group, last), method


def test_a_lost_connection_closes_its_pipe_by_itself():
    async def lost() -> tuple[bool, bool]:
        reader, writer = asyncio.StreamReader(), SimpleNamespace(closed=False)
        writer.close = lambda: setattr(writer, "closed", True)
        connection = Connection(reader, writer)
        connection.start()
        reader.feed_eof()
        ended = await connection.events.get() is None
        await asyncio.sleep(0)
        return ended, writer.closed

    assert asyncio.run(lost()) == (True, True)


@pytest.mark.skipif(sys.platform != "win32", reason="the installer is for Windows")
def test_the_installed_service_is_found_when_nothing_names_one(tmp_path, monkeypatch):
    monkeypatch.delenv("LB_LBD", raising=False)
    monkeypatch.setenv("PATH", str(tmp_path))
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    with pytest.raises(errors.ServiceUnavailable):
        lbd_path()
    program = tmp_path / "Programs" / "Luzarix Browser" / "lbd.exe"
    program.parent.mkdir(parents=True)
    program.write_bytes(b"")
    assert lbd_path() == program
    monkeypatch.setenv("LB_LBD", "elsewhere")
    assert lbd_path() == Path("elsewhere")
