"""Popups of an offscreen window (spike A-01), driven the service's way: a context on a gateway route opens a page
served from memory, and native input over `lbc/1` opens `<select>`, the date picker, the context menu and a JavaScript
alert. Each popup must work while nothing reaches the user's screen: the select and the date picker take a choice
from the keyboard (the page sees `change` with the new value), the select one from the mouse too - its open list is in
the page's frames (`frames.open`) and gone from them afterwards -, the context menu opens and closes, the alert is
reported as `dialog.opened` and answered with `dialogs.answer` (the page goes on), and after every step the engine
has no shown window on the caller's desktop.

Usage: python engine/build/offscreen_popups.py --out <folder> [--exe <chrome.exe>] [--scenario <name> ...]

The folder receives `<scenario>/events.json` (what the page saw) and `popups.json`, the summary.
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages, processes, top_level_windows
from lbc_host import Host, Route
from ring_picture import newest

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a010"
# Controls at fixed CSS positions, so the clicks need no layout query. Every event the page sees is posted.
PAGE = b"""<!doctype html><meta charset="utf-8"><title>popups</title>
<style>body{margin:0;font:16px Arial}#s,#d,#dp,#a{position:absolute;left:20px;width:200px;height:30px}
#s{top:20px}#s option{background:#0a5ac8;color:#0a5ac8}#d{top:80px}#dp{top:80px;left:260px;width:120px}#a{top:200px}#t{position:absolute;left:300px;top:260px}</style>
<select id="s"><option>Alpha</option><option>Beta</option><option>Gamma</option><option>Delta</option></select>
<input id="d" type="date" value="2026-12-06"><button id="dp">Pick a date</button>
<button id="a">Alert</button><p id="t">Right-click here for the context menu.</p>
<script>
const post = (o) => fetch("/report", {method: "POST", body: JSON.stringify(o)});
for (const type of ["mousedown", "mouseup", "click", "contextmenu", "change"]) {
  addEventListener(type, (e) => post({type, target: e.target.id, trusted: e.isTrusted, x: e.clientX, y: e.clientY,
                                      button: e.button, detail: e.detail, value: e.target.value}), true);
}
document.getElementById("dp").onclick = () => document.getElementById("d").showPicker();
document.getElementById("a").onclick = () => { alert("Luzarix alert"); post({type: "alert-closed"}); };
post({type: "ready"});
</script>"""


def click(x: int, y: int, button: str = "left") -> tuple[str, dict]:
    return "input.mouse", {"event": {"action": "click", "x": x, "y": y, "button": button, "click_count": 1}}


def look(name: str) -> tuple[str, dict]:
    """Remembers the frame's colour inside the list of the open select, below its box."""
    return "look", {"name": name}


def key(code: str) -> tuple[str, dict]:
    return "input.key", {"event": {"action": "press", "code": code}}


# A point of the open list of the select (CSS pixels, the model's screen has one device pixel for each).
LIST_AT = (120, 78)
# Each scenario: the steps, then what the page must have seen (None: only the desktop is checked).
SCENARIOS = {
    "base": ([], None),
    "select": ([click(120, 35), key("ArrowDown"), key("Enter")], {"type": "change", "target": "s", "value": "Beta"}),
    # The list opens below the box (20-50), its entries at least 15 px high: the click lands on the second or third.
    "select by mouse": ([look("before"), click(120, 35), look("open"), click(120, LIST_AT[1]), look("closed")],
                        {"type": "change", "target": "s"}),
    "date": ([click(320, 95), key("ArrowRight"), key("Enter")],
             {"type": "change", "target": "d", "value": "2026-12-07"}),
    # The paragraph's text is at 276-294 (its top margin): the right click lands on it.
    "context": ([click(400, 285, "right"), key("Escape")], {"type": "contextmenu", "target": "t"}),
    # A JavaScript dialog blocks the page until the API answers it: `dialog.opened`, then `dialogs.answer`.
    "alert": ([click(120, 215), ("answer_dialog", {})], {"type": "alert-closed"}),
}
# The list's own colours in the page's frames while it is open.
LOOKS = {"before": False, "open": True, "closed": False}
LIST_COLOUR = [10, 90, 200]
SETTLE_SECONDS = 1.5
OPEN_SECONDS = 0.8


def on_screen(host: Host) -> list[dict]:
    pids = {p["ProcessId"] for p in processes(host.host_dir.name)}
    return [w.__dict__ for w in top_level_windows(pids) if w.on_screen]


def run(exe: Path, route: Route, name: str, out: Path) -> dict:
    steps, wanted = SCENARIOS[name]
    folder = out / name
    folder.mkdir(parents=True, exist_ok=True)
    pages = Pages({"/": PAGE})
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-popups-")), route=route)
    shown: list[dict] = []
    dialogs: list[dict] = []
    looks: dict[str, bool] = {}
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        pages.wait(1, 30)
        time.sleep(SETTLE_SECONDS)
        frames = host.call("frames.open", {"profile": PROFILE, "page": page, "kind": "ring"}, timeout=10)
        for method, params in steps:
            if method == "look":
                colour = newest(frames["name"], int(frames["size_bytes"])).pixel(*LIST_AT)
                looks[params["name"]] = all(abs(a - b) <= 8 for a, b in zip(colour, LIST_COLOUR, strict=True))
            elif method == "answer_dialog":
                opened = host.wait_event("dialog.opened", 10)
                dialogs.append(opened)
                host.call("dialogs.answer", {"profile": PROFILE, "page": opened["page"], "accept": True}, timeout=10)
            else:
                host.call(method, {"profile": PROFILE, "page": page, **params}, timeout=10)
            time.sleep(OPEN_SECONDS)
            shown += on_screen(host)
        time.sleep(OPEN_SECONDS)
        shown += on_screen(host)
    finally:
        host.stop()
        pages.close()
    events = [e for e in pages.reports if e.get("type") != "ready"]
    (folder / "events.json").write_text(json.dumps(events, indent=1), encoding="utf-8")
    # Reports of the page itself (no `trusted` member) count as they are; input events must be trusted.
    seen = wanted is None or any(all(e.get(k) == v for k, v in wanted.items()) and e.get("trusted", True) for e in events)
    return {"page_saw_it": seen, "wanted": wanted, "page_events": events, "dialogs": dialogs, "windows_on_screen": shown,
            "looks": looks}


def passed(result: dict) -> bool:
    return (result["page_saw_it"] and not result["windows_on_screen"]
            and all(LOOKS[name] == seen for name, seen in result["looks"].items()))


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--scenario", action="append", choices=sorted(SCENARIOS))
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        summary = {name: run(args.exe, route, name, args.out) for name in (args.scenario or SCENARIOS)}
    finally:
        route.close()
    (args.out / "popups.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    for name, result in summary.items():
        print(f"{name}: page saw it {result['page_saw_it']}, {len(result['page_events'])} page events, "
              f"on screen {len(result['windows_on_screen'])}, looks {result['looks']}")
    return 0 if all(passed(result) for result in summary.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
