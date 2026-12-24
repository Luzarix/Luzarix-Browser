"""Expectations of the client-rect surface (row 13) for surfaces_check.py: every model reports Chrome's own
rectangles (ADR 0010: nothing is changed after layout), and reads repeat."""

from __future__ import annotations

from surfaces_run import results

WINDOWS = ["main", "iframe-same", "iframe-cross"]


def check_client_rects(checks, stock: dict, runs: dict[str, dict]) -> None:
    checks.surface = "client_rects"
    for context in WINDOWS:
        base = results(stock, context).get("client_rects")
        if not base:
            continue
        for label, run_ in runs.items():
            mine = results(run_, context).get("client_rects") or {}
            checks.expect(f"client rects {label} {context}: Chrome's own rectangles", mine == base, [base, mine])
            checks.expect(f"client rects {label} {context}: reads repeat", mine.get("text") == mine.get("text_again"),
                          mine)
