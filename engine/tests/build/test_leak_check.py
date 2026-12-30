"""The leak suite's pure parts: the STUN Binding answer and the verdict over sampled sockets, log and candidates."""

from __future__ import annotations

import socket
import struct

import leak_check
import stun_server

TRANSACTION = bytes(range(12))


def request() -> bytes:
    return struct.pack("!HHI", stun_server.BINDING_REQUEST, 0, stun_server.MAGIC) + TRANSACTION


def test_a_binding_request_gets_the_source_as_xor_mapped_address():
    answer = stun_server.binding_answer(request(), ("127.0.0.1", 50000))
    kind, length, magic = struct.unpack("!HHI", answer[:8])
    assert (kind, length, magic, answer[8:20]) == (stun_server.BINDING_SUCCESS, 12, stun_server.MAGIC, TRANSACTION)
    attribute, size, _, family, port, address = struct.unpack("!HHBBHI", answer[20:32])
    assert (attribute, size, family) == (stun_server.XOR_MAPPED_ADDRESS, 8, 1)
    assert port ^ (stun_server.MAGIC >> 16) == 50000
    assert socket.inet_ntoa(struct.pack("!I", address ^ stun_server.MAGIC)) == "127.0.0.1"


def test_anything_but_a_binding_request_is_ignored():
    assert stun_server.binding_answer(b"\x00\x02" + request()[2:], ("127.0.0.1", 1)) is None
    assert stun_server.binding_answer(b"short", ("127.0.0.1", 1)) is None


CLEAN = {"candidates": ["candidate:1 1 udp 1 1a2b.local 5 typ host"], "own": ["192.168.1.x"],
         "ports": [61234]}


class NoStun:
    sources: list = []


def test_the_verdict_names_each_leak():
    seen = [{"kind": "tcp", "remote": "127.0.0.1:9000", "state": "Established"},
            {"kind": "tcp", "remote": "93.184.215.14:443", "state": "Established"},
            {"kind": "tcp", "remote": "0.0.0.0:0", "state": "Bound"},
            {"kind": "udp", "local": "192.168.1.20:5353"}]
    log = "luzarix: refused the system resolver for example.com\n"
    report = {"candidates": ["candidate:1 1 udp 1 192.168.1.20 50000 typ host"], "own": ["127.0.0.x"],
              "ports": [40000]}
    result = leak_check.verdict(seen, {"127.0.0.1:9000"}, log, report, NoStun(), [], 4242, {"192.168.1.20"})
    assert result["checks"] == {"tcp only to the gateway": False, "udp only on loopback": False,
                                "no refused attempt": False, "Chrome's own DNS client asks for the names": True,
                                "webrtc gathered": True,
                                "no own address in candidates": False,
                                "a TCP connection's own address is the model's": False,
                                "its port is one Windows gives": False, "stun asked by the gateway": False}
    assert result["leaked_addresses"] == ["192.168.1.20"]


def test_a_clean_run_passes_everything_but_the_stun_owner_without_requests():
    seen = [{"kind": "tcp", "remote": "127.0.0.1:9000", "state": "Established"},
            {"kind": "udp", "local": "127.0.0.1:61000"}]
    result = leak_check.verdict(seen, {"127.0.0.1:9000"}, "", CLEAN, NoStun(), [], 4242, {"192.168.1.20"})
    assert [name for name, ok in result["checks"].items() if not ok] == ["stun asked by the gateway"]


def test_names_that_all_take_the_fallback_are_named():
    def failed(period: str) -> list[str]:
        log = "".join(f"luzarix: resolved host{n}.test{period} through the gateway\n" for n in range(9))
        result = leak_check.verdict([], set(), log, CLEAN, NoStun(), [4242], 4242, set())
        return [name for name, ok in result["checks"].items() if not ok]
    assert failed("") == ["Chrome's own DNS client asks for the names"]
    assert not failed("."), "the names of WebRTC"


def test_names_the_resolver_fails_for_do_not_count():
    log = "".join(f"luzarix: resolved host{n}.test through the gateway\n" for n in range(9))
    lost = {f"host{n}.test" for n in range(7)}
    result = leak_check.verdict([], set(), log, CLEAN, NoStun(), [4242], 4242, set(), lost)
    assert all(result["checks"].values())


def test_stun_sent_by_the_gateway_passes():
    seen = [{"kind": "tcp", "remote": "127.0.0.1:9000", "state": "Established"}]
    result = leak_check.verdict(seen, {"127.0.0.1:9000"}, "", CLEAN, NoStun(), [4242], 4242, {"192.168.1.20"})
    assert all(result["checks"].values())


def test_without_udp_no_stun_request_may_arrive():
    quiet = leak_check.verdict([], set(), "", CLEAN, NoStun(), [], None, set())
    assert all(quiet["checks"].values())
    asked = NoStun()
    asked.sources = [("127.0.0.1", 50000)]
    result = leak_check.verdict([], set(), "", CLEAN, asked, [4242], None, set())
    assert [name for name, passed in result["checks"].items() if not passed] == ["no stun request leaves"]
