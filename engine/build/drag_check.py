"""Drags, touch and pen of the API (WU-B4-06): what a page starts to drag follows the API's pointer inside the engine,
on an offscreen context of a gateway route.

Pass: an element is dragged onto another with the events, the data and the screen points a person's drag has; a frame of
another site is not told of it (Chrome keeps a page's own drags out of there) but takes files from outside; a resting pointer is told again and again; Escape ends a drag without a drop; dragging
over text selects it; files dropped by `input.carry` are read by the page; a finger taps and scrolls, a pen presses
with its pressure and tilt.

Usage: python engine/build/drag_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b407"
ZONE = """zone.addEventListener("dragover", (e) => e.preventDefault());
zone.addEventListener("drop", async (e) => { e.preventDefault(); const files = [...e.dataTransfer.files];
  tell("dropped", {text: e.dataTransfer.getData("text/plain"), types: [...e.dataTransfer.types],
    files: await Promise.all(files.map(async (f) => [f.name, await f.text()]))}); });"""
PAGE = ("""<!doctype html><meta charset="utf-8"><title>drag</title><style>body{margin:0;height:3000px}
div{position:absolute;width:120px;height:60px}</style>
<div id="card" draggable="true" style="left:20px;top:20px;background:#fc0">card</div>
<div id="zone" style="left:400px;top:20px;background:#9cf">zone</div>
<p id="text" style="position:absolute;left:20px;top:120px;margin:0;font:20px/30px Arial">some words to select</p>
<button id="tap" style="position:absolute;left:20px;top:200px;width:120px;height:60px">tap</button>
<iframe id="frame" style="position:absolute;left:400px;top:120px;width:200px;height:120px;border:0"></iframe><script>
window.log = []; window.told = [];
const tell = (name, value) => told.push([name, value]);
const zone = document.getElementById("zone");
document.getElementById("card").addEventListener("dragstart", (e) => { e.dataTransfer.setData("text/plain", "card 1");
  e.dataTransfer.effectAllowed = "move"; });
for (const kind of ["dragstart", "drag", "dragenter", "dragover", "drop", "dragend", "mousemove", "mouseup", "click",
  "pointerdown", "pointerup"]) addEventListener(kind, (e) => log.push({kind, target: e.target.id, trusted: e.isTrusted,
  x: e.clientX, off: [e.screenX - e.clientX, e.screenY - e.clientY], effect: e.dataTransfer?.dropEffect,
  buttons: e.buttons, pointer: e.pointerType, pressure: e.pressure, tilt: e.tiltX}), true);
""" + ZONE + """
addEventListener("message", (e) => told.push(e.data));
document.getElementById("frame").src = new URLSearchParams(location.search).get("other") + "/inner.html";
document.getElementById("frame").onload = () => fetch("/report", {method: "POST", body: "{}"});
</script>""").encode()
INNER = ("""<!doctype html><style>body{margin:0;height:120px}</style><body id="zone"><script>const zone = document.body;
const tell = (name, value) => parent.postMessage(["frame " + name, value], "*");
""" + ZONE + "</script>").encode()
CARD, HERE, FRAME, TAP = (60, 50), (460, 50), (500, 180), (80, 230)


class Page:
    def __init__(self, host: Host):
        self.host, self.id = host, host.wait_event("page.created", 30)["page"]["id"]

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.id, **params}, timeout=60)

    def value(self, expression: str):
        return self.ask("script.evaluate", expression=expression, world="main")["value"]

    def play(self, *events: tuple[int, dict]) -> None:
        self.ask("input.schedule", events=[{"at_ms": at, "event": event} for at, event in events])

    def taken(self) -> dict:
        """What the page saw since the last time."""
        time.sleep(0.5)
        return self.value("({log: log.splice(0), told: told.splice(0)})")

    def refusal(self, method: str, **params) -> str | None:
        try:
            self.ask(method, **params)
        except EngineError as error:
            return error.kind
        return None


def mouse(action: str, at: tuple[float, float]) -> dict:
    return {"kind": "mouse", "action": action, "x": at[0], "y": at[1], "button": "left"}


def way(start: tuple, end: tuple, begin: int, steps: int = 10) -> list[tuple[int, dict]]:
    points = [(start[0] + (end[0] - start[0]) * i / steps, start[1] + (end[1] - start[1]) * i / steps)
              for i in range(1, steps + 1)]
    return [(begin + 20 * i, mouse("move", point)) for i, point in enumerate(points)]


def drag(page: Page, start: tuple, end: tuple, rest: int = 300) -> dict:
    page.play((0, mouse("move", start)), (60, mouse("down", start)), *way(start, end, 120),
              (320 + rest, mouse("up", end)))
    return page.taken()


def finger(action: str, at: tuple[float, float], **more) -> dict:
    return {"kind": "touch", "action": action, "points": [{"id": 1, "x": at[0], "y": at[1], **more}]}


def play(page: Page, out: Path) -> dict:
    page.taken()
    seen = {"element": drag(page, CARD, HERE), "rest": drag(page, CARD, HERE, rest=900)}
    page.play((0, mouse("move", (300, 300))), (50, mouse("move", (310, 300))))
    seen["after"] = page.taken()
    seen["frame"] = drag(page, CARD, FRAME)
    page.play((0, mouse("move", CARD)), (60, mouse("down", CARD)), *way(CARD, HERE, 120),
              (400, {"kind": "key", "action": "press", "key": "Escape"}), (500, mouse("up", HERE)))
    seen["escape"] = page.taken()
    drag(page, (22, 135), (130, 135))
    seen["selection"] = page.value("String(getSelection())")
    file = out / "dropped.txt"
    file.write_text("from a file", encoding="utf-8")
    page.ask("input.carry", files=[str(file.resolve())], x=380, y=0)
    seen["busy"] = page.refusal("input.carry", files=[str(file.resolve())], x=380, y=0)
    page.play(*way((380, 0), HERE, 0), (500, mouse("up", HERE)))
    seen["files"] = page.taken()
    page.ask("input.carry", files=[str(file.resolve())], x=380, y=0)
    page.play(*way((380, 0), FRAME, 0), (500, mouse("up", FRAME)))
    seen["frame files"] = page.taken()
    page.play((0, finger("start", TAP)), (80, finger("end", TAP)))
    seen["tap"] = page.taken()
    page.play((0, finger("start", TAP, tilt=[20, 0], force=0.5)), (80, finger("end", TAP, tilt=[20, 0])))
    seen["pen"] = page.taken()
    page.play((0, finger("start", (200, 500))), *[(20 * i, finger("move", (200, 500 - 20 * i))) for i in range(1, 16)],
              (400, finger("end", (200, 200))))
    time.sleep(1)
    seen["scrolled"] = page.value("scrollY")
    return seen


def run(exe: Path, out: Path, route: Route) -> dict:
    site = Pages({"/": PAGE, "/inner.html": INNER})
    host = Host(exe, work_folder("lb-drag-"), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        other = f"http://localhost:{site.server.server_port}"
        host.open(PROFILE, model, host.profile_dir, [site.url(f"/?other={other}")],
                  restore_session=False)
        page = Page(host)
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")
        return play(page, out)
    finally:
        host.stop()
        site.close()


def kinds(part: dict, target: str | None = None) -> list[str]:
    return [e["kind"] for e in part["log"] if target is None or e["target"] == target]


def one(part: dict, kind: str) -> dict:
    return next((e for e in part["log"] if e["kind"] == kind), {})


def dropped(part: dict, name: str = "dropped") -> dict:
    return next((value for told, value in part["told"] if told == name), {})


def failures(seen: dict) -> list[str]:
    element, tap, pen = seen["element"], seen["tap"], seen["pen"]
    order = [k for k in kinds(element) if k in ("dragstart", "drop", "dragend")]
    offsets = {tuple(e["off"]) for e in element["log"] if e["kind"] in ("mousemove", "dragover", "drop", "dragend")}
    checks = {
        "an element is dropped": order == ["dragstart", "drop", "dragend"] and dropped(element).get("text") == "card 1",
        "the source learns what was done": one(element, "dragend").get("effect") == "move",
        "the target is entered and crossed": {"dragenter", "dragover"} <= set(kinds(element, "zone")),
        "all events are trusted": all(e["trusted"] for part in (element, seen["files"], tap) for e in part["log"]),
        "the screen points are the pointer's": len(offsets) == 1,
        "no click after a drop": not {"mouseup", "click"} & set(kinds(element)),
        "the button is up after a drop": one(seen["after"], "mousemove").get("buttons") == 0,
        "a resting pointer is told": kinds(seen["rest"], "zone").count("dragover") >= 10,
        "a frame of another site is not told": not seen["frame"]["told"]
        and one(seen["frame"], "dragend").get("effect") == "none",
        "a frame of another site takes files": dropped(seen["frame files"], "frame dropped").get("files")
        == [["dropped.txt", "from a file"]],
        "Escape drops nothing": not seen["escape"]["told"] and one(seen["escape"], "dragend").get("effect") == "none",
        "a drag over text selects it": seen["selection"].startswith("some words"),
        "one drag at a time": seen["busy"] == "conflict",
        "files are read by the page": dropped(seen["files"]) == {"text": "", "types": ["Files"],
                                                                "files": [["dropped.txt", "from a file"]]},
        "a finger taps": one(tap, "pointerdown").get("pointer") == "touch" and "click" in kinds(tap, "tap"),
        "a finger scrolls": seen["scrolled"] > 100,
        "a pen has pressure and tilt": (one(pen, "pointerdown").get("pointer"), one(pen, "pointerdown").get("pressure"),
                                        one(pen, "pointerdown").get("tilt")) == ("pen", 0.5, 20),
    }
    return [name for name, passed in checks.items() if not passed]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        seen = run(args.exe or common.dev_exe(), args.out, route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "drag.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
