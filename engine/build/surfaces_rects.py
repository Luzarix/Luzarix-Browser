"""Expectations of the client-rect surface (row 13) for surfaces_check.py: off by default (model A reports Chrome's
own rectangles); switched on (model B), text edges move while whole-pixel boxes and layout stay, reads repeat, and an
element and a Range over its text keep the relation they have in Chrome."""

from __future__ import annotations

import copy

from surfaces_run import results

WINDOWS = ["main", "iframe-same", "iframe-cross"]


def with_client_rects(model: dict) -> dict:
    out = copy.deepcopy(model)
    out["noise"]["client_rects"] = True
    return out


def relations(rects: dict) -> list[bool]:
    """How the element's and the Range's rectangles relate (equal or not), which noise must not change."""
    return [rects["range"] == rects["text"], rects["range_rects"] == rects["text_rects"],
            rects["text_rects"][:1] == [rects["text"]]]


def check_client_rects(checks, stock: dict, off: dict, on: dict) -> None:
    for context in WINDOWS:
        base = results(stock, context).get("client_rects")
        if not base:
            continue
        quiet, moved = (results(r, context).get("client_rects") or {} for r in (off, on))
        checks.expect(f"client rects {context}: off by default", quiet == base, [base, quiet])
        checks.expect(f"client rects {context}: text edges move", moved.get("text") != base["text"] and
                      moved.get("range") != base["range"], [base, moved])
        checks.expect(f"client rects {context}: whole-pixel boxes and layout stay",
                      moved.get("box") == base["box"] and moved.get("layout") == base["layout"], [base, moved])
        checks.expect(f"client rects {context}: reads repeat", moved.get("text") == moved.get("text_again"), moved)
        checks.expect(f"client rects {context}: element and Range agree as in Chrome",
                      moved and relations(moved) == relations(base), [base, moved])
