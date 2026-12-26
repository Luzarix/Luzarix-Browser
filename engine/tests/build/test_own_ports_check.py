"""Pure parts of the check of the engine's end of its connections."""

from __future__ import annotations

import own_ports_check as check

GOOD = [("127.31.7.9", port) for port in check.PORTS[:check.REQUESTS]]


def test_an_address_and_ports_of_its_own_pass():
    assert check.failures([], GOOD) == []


def test_windows_choice_is_named():
    peers = [("127.0.0.1", 50000 + number) for number in range(check.REQUESTS)]
    assert check.failures([], peers) == ["not one address of its own: ['127.0.0.1']", "400 ports of Windows' choice"]


def test_lost_requests_and_a_port_taken_twice_are_named():
    assert check.failures([3], [*GOOD, GOOD[0]]) == ["1 of 400 requests failed", "1 ports came again"]
    assert check.failures([], GOOD[1:]) == ["only 399 connections"]
    assert check.failures(None, []) == ["the page never reported"]
