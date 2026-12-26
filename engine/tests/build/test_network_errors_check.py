"""Pure parts of the check of failed connections."""

from __future__ import annotations

import network_errors_check as check

SEEN = {site: f"navigation_failed: net::{error}" for site, (_, error) in check.SITES.items()}


def test_the_errors_of_a_direct_connection_pass():
    assert check.failures(SEEN) == []


def test_an_error_of_a_proxy_is_named():
    seen = {**SEEN, "closed.example.com": "navigation_failed: net::ERR_SOCKS_CONNECTION_FAILED",
            "late.example.com": "it loaded"}
    assert check.failures(seen) == ["closed.example.com: navigation_failed: net::ERR_SOCKS_CONNECTION_FAILED",
                                    "late.example.com: it loaded"]
