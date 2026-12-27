"""Input that comes before a page has drawn anything, a part of `input_check.py`. Chrome drops a press, a key and a wheel
then: a person would not see what they press. A call of the API must not get lost without a word (2026-12-27: `print()`
"hung" on a busy computer, the click had never arrived), nor may a page see a press ahead of its first paint, which no
person can make. So the input waits for the drawing, in its order, and a page that draws nothing gives an error.

The style sheet of the page comes late, which holds up its first paint for as long.
"""

from __future__ import annotations

import json
import time
from pathlib import Path

from engine_session import Pages
from lbc_host import EngineError, Host, Route
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000a03b"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>early</title><script>
const seen = [];
for (const type of ["mousedown", "click", "keydown", "wheel", "mouseup"]) {
  addEventListener(type, (event) => seen.push([type, event.isTrusted, event.timeStamp]), true);
}
const report = () => ({seen, value: document.querySelector("input")?.value,
                       paint: performance.getEntriesByType("paint")[0]?.startTime ?? null});
fetch("/report", {method: "POST", body: "{}"});
</script><link rel="stylesheet" href="/late.css"><body>text <input autofocus></body>"""
# Seconds until the style sheet arrives: the page that draws late, the one that does not in the time input waits.
LATE, NEVER = 1.5, 30
AT = {"x": 200, "y": 200}
STEPS = [
    ("input.schedule", {"events": [
        {"at_ms": 0, "event": {"kind": "mouse", "action": "move", "x": 150, "y": 150}},
        {"at_ms": 20, "event": {"kind": "mouse", "action": "down", **AT, "button": "left", "click_count": 1}},
        {"at_ms": 90, "event": {"kind": "mouse", "action": "up", **AT, "button": "left", "click_count": 1}}]}),
    ("input.wheel", {"event": {**AT, "delta_y": 100, "delta_mode": "pixel"}}),
    ("input.key", {"event": {"action": "press", "code": "KeyA"}}),
]


def run(exe: Path, route: Route, model: dict, late: float, steps: list) -> dict:
    """One page whose style sheet takes `late` seconds; the steps follow as soon as its first script ran."""
    pages = Pages({"/": PAGE, "/late.css": b"body{margin:0}"})
    pages.delays["/late.css"] = late
    host = Host(exe, work_folder("lb-input-early-"), route=route)
    try:
        host.start()
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not pages.wait(1, 30):
            raise SystemExit("the page did not start")
        begun, problem = time.monotonic(), None
        try:
            for method, params in steps:
                host.call(method, {"profile": PROFILE, "page": page, **params}, timeout=20)
        except EngineError as error:
            problem = error.kind
        took = time.monotonic() - begun
        time.sleep(0.5)
        answer = host.call("script.evaluate", {"profile": PROFILE, "page": page, "expression": "report()",
                                               "world": "main"})["value"]
    finally:
        host.stop()
        pages.close()
    return {**answer, "took": round(took, 2), "problem": problem}


def checks(late: dict, never: dict) -> dict:
    kinds = [kind for kind, _, _ in late["seen"]]
    return {
        "input before the first paint arrives, in its order":
            late["problem"] is None and kinds == ["mousedown", "mouseup", "click", "wheel", "keydown"],
        "and not ahead of the paint":
            late["paint"] is not None and all(at >= late["paint"] for _, _, at in late["seen"]),
        "input for a page that draws nothing is an error": never["problem"] == "timeout" and not never["seen"],
    }


def play(exe: Path, route: Route, model_file: Path) -> dict:
    """Both runs and what they show: {late, never, checks}."""
    model = json.loads(model_file.read_text(encoding="utf-8"))
    late, never = run(exe, route, model, LATE, STEPS), run(exe, route, model, NEVER, STEPS[-1:])
    return {"late": late, "never": never, "checks": checks(late, never)}
