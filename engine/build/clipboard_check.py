"""The clipboard of an offscreen profile (WU-B4-06, docs/surfaces.md row 30): `clipboard.set` and `clipboard.get` over
`lbc/1`, and a page that pastes and copies with the keyboard.

Pass: a text set by the service is pasted by Ctrl+V; what a page copies with Ctrl+C comes back as text and HTML; empty
content clears; the computer's clipboard never changes. Its content is not read: Windows counts the changes.

Usage: python engine/build/clipboard_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import ctypes
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b406"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>clipboard</title>
<textarea id="field"></textarea><p id="words">copied <b>here</b></p>
<script>fetch("/report", {method: "POST", body: "{}"});</script>"""
SET_TEXT = "from the service — ü 你好"
COPIED = "copied here"


def computer_changes() -> int:
    """How often the computer's clipboard has changed since the session began."""
    return ctypes.windll.user32.GetClipboardSequenceNumber()


def failures(seen: dict) -> list[str]:
    copied = seen["copied"]
    checks = {
        "the page pasted what the service set": seen["pasted"] == SET_TEXT,
        "the service reads what it set": seen["set"].get("text") == SET_TEXT,
        "the copied text comes back": copied.get("text", "").strip() == COPIED,
        "the copied HTML comes back": "here</b>" in copied.get("html", ""),
        "empty content clears": seen["cleared"] == {},
        "the computer's clipboard is untouched": seen["computer_changes"] == 0,
    }
    return [name for name, passed in checks.items() if not passed]


class Page:
    """The page of one host's context."""

    def __init__(self, host: Host):
        self.host = host
        self.id = host.wait_event("page.created", 30)["page"]["id"]

    def evaluate(self, expression: str):
        return self.host.call("script.evaluate", {"profile": PROFILE, "page": self.id, "expression": expression,
                                                  "world": "main"})["value"]

    def press(self, code: str) -> None:
        self.host.call("input.key", {"profile": PROFILE, "page": self.id,
                                     "event": {"action": "press", "code": code, "modifiers": ["control"]}})
        time.sleep(0.5)


def play(host: Host, page: Page) -> dict:
    def clipboard() -> dict:
        return host.call("clipboard.get", {"profile": PROFILE})

    before = computer_changes()
    host.call("clipboard.set", {"profile": PROFILE, "content": {"text": SET_TEXT}})
    seen = {"set": clipboard()}
    page.evaluate("document.getElementById('field').focus()")
    page.press("KeyV")
    seen["pasted"] = page.evaluate("document.getElementById('field').value")
    page.evaluate("document.activeElement.blur(); "
                  "getSelection().selectAllChildren(document.getElementById('words'))")
    page.press("KeyC")
    seen["copied"] = clipboard()
    host.call("clipboard.set", {"profile": PROFILE, "content": {}})
    seen["cleared"] = clipboard()
    seen["computer_changes"] = computer_changes() - before
    return seen


def run(exe: Path, route: Route) -> dict:
    pages = Pages({"/": PAGE})
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-clipboard-")), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [pages.url("/")], restore_session=False)
        page = Page(host)
        if not pages.wait(1, 30):
            raise SystemExit("the page did not load")
        time.sleep(1)
        return play(host, page)
    finally:
        host.stop()
        pages.close()


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        seen = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "clipboard.json").write_text(
        json.dumps({"failures": problems, **seen}, indent=1, ensure_ascii=False), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(json.dumps(seen, ensure_ascii=True))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
