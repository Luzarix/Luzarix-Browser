"""The questions a check asks the DNS endpoint beside the engine."""

from __future__ import annotations

import socket
import threading

import dns_probe
import pytest


@pytest.fixture
def endpoint(monkeypatch):
    """A name server: "no such name" by default, a failure for `broken.test`, silence for `silent.test`."""
    monkeypatch.setattr(dns_probe, "PATIENCE", 0.3)
    server = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    server.bind(("127.0.0.1", 0))

    def serve() -> None:
        while True:
            try:
                question, asker = server.recvfrom(4096)
            except OSError:
                return
            if b"\x06silent" not in question:
                code = 2 if b"\x06broken" in question else 3
                server.sendto(question[:2] + bytes([0x81, 0x80 | code]) + question[4:], asker)
    threading.Thread(target=serve, daemon=True).start()
    yield server.getsockname()
    server.close()


def test_each_kind_of_question_is_asked(endpoint):
    assert dns_probe.answers(endpoint, ["shop.test"]) == {
        "shop.test": {"A": "no such name", "AAAA": "no such name", "HTTPS": "no such name"}}


def test_a_name_the_resolver_fails_for_is_told_from_silence(endpoint):
    said = {name: {"A": dns_probe.ask(endpoint, name, patience=0.3)[0]}
            for name in ("shop.test", "broken.test", "silent.test")}
    assert [one["A"] for one in said.values()] == ["no such name", "server failure", "silent"]
    assert dns_probe.unanswerable(said) == {"broken.test"}


def test_the_watch_counts_and_keeps_what_was_slow(endpoint):
    watch = dns_probe.Watch(endpoint)
    threading.Event().wait(1.3)
    assert watch.close() == {"asked": 1, "slow": []}
