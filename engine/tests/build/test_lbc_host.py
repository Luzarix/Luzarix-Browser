"""The check side of lbc/1: lines split across reads, answers matched by id, errors raised with their kind."""

from __future__ import annotations

import json
import queue
import threading
from pathlib import Path

import pytest

from lbc_host import EngineError, Host


class FakeConnection:
    """Answers each request through `reply(request)`; `chunks` are handed out by `recv_bytes` first."""

    def __init__(self, reply, chunks=()):
        self.reply, self.incoming = reply, queue.Queue()
        for chunk in chunks:
            self.incoming.put(chunk)

    def send_bytes(self, data: bytes) -> None:
        answer = self.reply(json.loads(data))
        if answer is not None:
            self.incoming.put(json.dumps(answer).encode() + b"\n")

    def recv_bytes(self) -> bytes:
        chunk = self.incoming.get(timeout=5)
        if chunk is None:
            raise EOFError
        return chunk


def connected(reply, chunks=(), route=None) -> Host:
    host = Host(exe=None, host_dir=None, route=route)
    host._connection = FakeConnection(reply, chunks)
    threading.Thread(target=host._read, daemon=True).start()
    return host


def test_events_split_across_reads_arrive_whole():
    host = connected(lambda request: None, [b'{"jsonrpc":"2.0","method":"page.created","par', b'ams":{"page":{"id":"p1"}}}\n'])
    assert host.wait_event("page.created", 5)["page"]["id"] == "p1"


def test_nobody_waits_for_an_engine_that_is_gone():
    host = connected(lambda request: None)
    threading.Timer(0.2, lambda: host._connection.incoming.put(None)).start()
    for _ in range(2):  # the call that waits, and one that comes later
        with pytest.raises(EngineError) as gone:
            host.call("pages.list", {}, timeout=5)
        assert gone.value.kind == "engine_gone"


def test_a_request_from_the_engine_keeps_its_id():
    host = connected(lambda request: None, [b'{"jsonrpc":"2.0","id":1,"method":"host.hello","params":{"pid":7}}\n'])
    hello = host.wait_event("host.hello", 5)
    assert hello["_id"] == 1 and hello["pid"] == 7


def test_answers_are_matched_by_id_and_errors_carry_their_kind():
    def reply(request):
        if request["method"] == "contexts.flush":
            return {"jsonrpc": "2.0", "id": request["id"], "result": {}}
        return {"jsonrpc": "2.0", "id": request["id"],
                "error": {"code": -32000, "message": "unknown context", "data": {"kind": "not_found"}}}

    host = connected(reply)
    assert host.call("contexts.flush", {"profile": "x"}, timeout=5) == {}
    with pytest.raises(EngineError) as raised:
        host.call("contexts.digest", {"profile": "x"}, timeout=5)
    assert raised.value.kind == "not_found"


def test_a_host_on_a_route_starts_with_it_and_opens_contexts_on_it():
    class FakeRoute:
        def host_env(self):
            return {"LUZARIX_GATEWAY": "127.0.0.1:5", "LUZARIX_GATEWAY_TOKEN": "t"}

        def network(self):
            return {"gateway": "127.0.0.1:5", "token": "t"}

    sent = []

    def reply(request):
        sent.append(request)
        return {"jsonrpc": "2.0", "id": request["id"], "result": {}}

    host = connected(reply, route=FakeRoute())
    assert host.env["LUZARIX_GATEWAY"] == "127.0.0.1:5"
    host.open("p", {"device": {}}, Path("x") / "user-data", ["about:blank"], restore_session=False)
    params = sent[-1]["params"]
    assert sent[-1]["method"] == "contexts.open"
    assert params["network"] == {"gateway": "127.0.0.1:5", "token": "t"}
    assert params["settings"]["restore_session"] is False
