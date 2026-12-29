"""The WebRTC check's reading of candidates and its verdicts, on reports as Chrome for Testing 159 and an engine with a
leak would send them."""

import copy

import webrtc_check

NAME = "0d5a2b1c-3e4f-4a6b-8c7d-9e0f1a2b3c4d.local"
HOST = f"candidate:842163049 1 udp 2113937151 {NAME} 54321 typ host generation 0 ufrag Ab+/ network-cost 999"
OUTER = ("candidate:1677722 1 udp 1677729535 203.0.113.9 40112 typ srflx raddr 0.0.0.0 rport 0 generation 0 ufrag Ab+/ "
         "network-cost 999")
HIDDEN = {"stun": {"candidates": [HOST, OUTER], "complete": True}, "plain": {"candidates": [HOST], "complete": True},
          "connected": {"echo": "echo hello", "local": ["host", "udp", "", "unknown"]}, "microphone": "prompt"}
LAN = webrtc_check.LAN_ADDRESS
ALLOWED = {"stun": {"candidates": []}, "microphone": "granted", "connected": {"echo": "echo hello"},
           "plain": {"candidates": [
               f"candidate:1 1 udp 2122260223 {LAN} 50000 typ host generation 0 ufrag x network-id 1",
               f"candidate:2 1 tcp 1518280447 {LAN} 9 typ host tcptype active generation 0 ufrag x network-id 1"]}}


def test_a_candidate_keeps_only_what_is_the_same_in_every_run():
    assert webrtc_check.shape(HOST) == webrtc_check.HOST
    assert webrtc_check.shape(OUTER) == webrtc_check.OUTER


def test_chromes_report_passes():
    assert all(webrtc_check.hidden_checks(HIDDEN, {"10.0.0.7"}).values())
    assert all(webrtc_check.allowed_checks(ALLOWED, {"10.0.0.7"}).values())


def test_a_missing_name_and_a_real_address_are_found():
    without_name = copy.deepcopy(HIDDEN)
    without_name["stun"]["candidates"] = [OUTER]
    without_name["plain"]["candidates"] = []
    failed = {name for name, passed in webrtc_check.hidden_checks(without_name, set()).items() if not passed}
    assert failed == {"candidates as Chrome's (STUN)", "candidates as Chrome's (no server)", "one name of the local address"}
    leak = copy.deepcopy(ALLOWED)
    leak["plain"]["candidates"].append("candidate:3 1 udp 2122194687 10.0.0.7 50001 typ host generation 0 ufrag x")
    failed = {name for name, passed in webrtc_check.allowed_checks(leak, {"10.0.0.7"}).items() if not passed}
    assert failed == {"the model's address only", "no own address with a permission"}


def test_a_network_without_udp_shows_the_name_only():
    blocked = copy.deepcopy(HIDDEN)
    blocked["stun"]["candidates"] = [HOST]
    assert all(webrtc_check.hidden_checks(blocked, set(), webrtc_check.BLOCKED).values())
    assert not all(webrtc_check.hidden_checks(HIDDEN, set(), webrtc_check.BLOCKED).values())
