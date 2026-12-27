"""What the engine tells and does about single elements (WU-B5-03, WU-B5-04), asked the service's way on an offscreen
context of a gateway route: `tracer.at_point`, a snapshot of one node, `element.locate` (where a press reaches an
element, the scroller around it, the options of a list) and `element.files` (the page's file dialog).

Pass: the hit test finds what lies on top, through a frame of another site; a covered button has no place to press, a
half covered one is pressed beside the cover, a wrapped link on its text; a click at the told place reaches the
element; a file dialog opened by a click takes the files and nothing appears on the desktop, while the page hears that
its window is not the active one, as under a real dialog; a picker nobody answers is closed after a person's time.

Usage: python engine/build/elements_check.py --out <folder> [--exe <chrome.exe>]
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

PROFILE = "00000000-0000-4000-8000-00000000b504"
BOX = "position:absolute;width:200px;height:40px;"
PAGE = f"""<!doctype html><meta charset="utf-8"><title>elements</title><style>body {{ margin: 0; height: 3000px }}
button {{ {BOX} }}</style>
<button id="free" style="left:20px;top:20px">Free</button>
<button id="under" style="left:20px;top:80px">Under</button><div id="cover" style="{BOX}left:20px;top:80px"></div>
<button id="half" style="left:20px;top:140px">Half</button>
<div id="half-cover" style="{BOX}left:20px;top:140px;width:130px"></div>
<p style="position:absolute;left:20px;top:200px;width:120px;margin:0;font:16px/24px Arial">Some words, then
<a id="link" href="#there">a link that wraps</a> around.</p>
<div id="list" style="position:absolute;left:300px;top:20px;width:200px;height:100px;overflow:auto">
<div style="height:600px"></div><button id="deep" style="position:static">Deep</button></div>
<select id="colour" style="position:absolute;left:300px;top:140px"><option value="r">Red<option value="g" disabled>Green
<option value="b" selected>Blue</select>
<input id="file" type="file" multiple style="position:absolute;left:300px;top:180px">
<iframe id="frame" style="position:absolute;left:300px;top:230px;width:220px;height:80px;border:0"></iframe>
<button id="pick" style="left:300px;top:330px">Pick</button>
<button id="far" style="left:20px;top:2000px">Far</button>
<script>
window.log = []; window.heard = [];
for (const kind of ["blur", "focus", "change"]) addEventListener(kind, () => heard.push(kind));
document.getElementById("pick").onclick = async () => {{
  const start = performance.now(); heard.length = 0;
  const end = await showOpenFilePicker().catch((problem) => problem.name);
  window.picked = [end, performance.now() - start > 1000, ...heard];
}};
for (const kind of ["mousedown", "click", "change"]) addEventListener(kind, (event) => log.push([kind, event.target.id,
  event.isTrusted]), true);
document.getElementById("frame").src = new URLSearchParams(location.search).get("other") + "/inner.html";
document.getElementById("frame").onload = () => fetch("/report", {{method: "POST", body: "{{}}"}});
</script>""".encode()
INNER = f"""<!doctype html><style>body {{ margin: 0 }}</style>
<button id="inner" style="{BOX}left:10px;top:10px">Inner</button>""".encode()
# Element → may a press reach it, inside which box (left, top, right, bottom)?
PLACES = {"free": (20, 20, 220, 60), "half": (150, 140, 220, 180), "link": (20, 200, 140, 272),
          "inner": (310, 240, 510, 280)}
OPTIONS = [["r", "Red", False, False], ["g", "Green", False, True], ["b", "Blue", True, False]]


class Page:
    def __init__(self, host: Host):
        self.host = host
        self.id = host.wait_event("page.created", 30)["page"]["id"]

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.id, **params}, timeout=60)

    def evaluate(self, expression: str):
        return self.ask("script.evaluate", expression=expression, world="main")["value"]

    def locate(self, name: str) -> dict:
        return self.ask("element.locate", element={"query": {"css": f"#{name}"}})

    def press(self, spot: dict) -> None:
        for action in ("move", "down", "up"):
            self.ask("input.mouse", raw=True, event={"action": action, "x": spot["x"], "y": spot["y"], "button": "left"})

    def refusal(self, method: str, **params) -> str | None:
        try:
            self.ask(method, **params)
        except EngineError as error:
            return error.kind
        return None


def name_of(answer: dict) -> str | None:
    return answer.get("node", {}).get("attributes", {}).get("id")


def places(page: Page) -> dict:
    seen = {name: page.locate(name) for name in (*PLACES, "under", "far", "deep", "colour")}
    page.press(seen["half"]["press"])
    page.press(seen["link"]["press"])
    time.sleep(0.5)
    refs = {name: answer["node"]["ref"] for name, answer in seen.items()}
    whole = page.ask("tracer.snapshot", scope="full", root=refs["colour"])["model"]["nodes"]
    return {"press": {name: answer.get("press") for name, answer in seen.items()},
            "scroller": {name: answer.get("scroller") for name, answer in seen.items() if name in ("free", "deep")},
            "occluded": seen["under"]["node"]["geometry"].get("occluded", False),
            "options": [[o["value"], o["label"], o["selected"], o["disabled"]] for o in seen["colour"]["options"]],
            "events": page.evaluate("log.filter(([kind]) => kind === 'click')"),
            "by ref": name_of(page.ask("element.locate", element={"ref": refs["free"]})),
            "root": whole[0]["ref"] == refs["colour"],
            "no such node": page.refusal("element.locate", element={"ref": "f0:n999999"}),
            "at point": [name_of(page.ask("tracer.at_point", x=x, y=y)) for x, y in ((40, 40), (40, 100), (400, 260))],
            "outside": page.ask("tracer.at_point", x=-5, y=-5)}


def files(page: Page, out: Path) -> dict:
    paths = [out / "one.txt", out / "two.txt"]
    for path in paths:
        path.write_text(path.name, encoding="utf-8")
    names = [str(path) for path in paths]
    seen = {"no dialog": page.ask("element.files", files=names)}
    page.evaluate("heard.length = 0")
    page.press(page.locate("file")["press"])
    time.sleep(1)
    seen["heard below it"] = page.evaluate("[...heard]")
    seen["open dialog"] = page.ask("element.files", files=names)
    time.sleep(0.5)
    seen["chosen"] = page.evaluate("Promise.all([...document.getElementById('file').files].map((f) => f.text()))")
    seen["change"] = page.evaluate("log.at(-1)")
    seen["heard"] = page.evaluate("heard")
    page.press(page.locate("pick")["press"])
    time.sleep(6)
    seen["picker"] = page.evaluate("window.picked")
    return seen


def run(exe: Path, route: Route, out: Path) -> dict:
    site = Pages({"/": PAGE, "/inner.html": INNER})
    host = Host(exe, work_folder("lb-elements-"), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        other = f"http://localhost:{site.server.server_port}"
        host.open(PROFILE, model, host.profile_dir, [site.url(f"/?other={other}")],
                  restore_session=False)
        page = Page(host)
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")
        time.sleep(1)
        return {"places": places(page), "files": files(page, out)}
    finally:
        host.stop()
        site.close()


def outside(spot: dict | None, box: tuple[int, int, int, int]) -> bool:
    return not spot or not (box[0] <= spot["x"] <= box[2] and box[1] <= spot["y"] <= box[3])


def failures(seen: dict) -> list[str]:
    found, press = seen["places"], seen["places"]["press"]
    problems = [f"{name}: pressed at {press[name]}, not in {box}" for name, box in PLACES.items()
                if outside(press[name], box)]
    problems += [f"{name}: a place to press {press[name]}" for name in ("under", "far", "deep") if press[name]]
    around = found["scroller"]["deep"] or {}
    checks = {
        "the scroller around an element": [round(around.get(key, 0)) for key in ("x", "y", "height")] == [300, 20, 100],
        "no scroller around another": found["scroller"]["free"] is None,
        "a covered element is occluded": found["occluded"],
        "the options of a list": found["options"] == OPTIONS,
        "clicks reach the elements": found["events"] == [["click", "half", True], ["click", "link", True]],
        "an element by its reference": found["by ref"] == "free",
        "a snapshot of one node": found["root"],
        "an unknown reference": found["no such node"] == "not_found",
        "the hit test": found["at point"] == ["free", "cover", "inner"],
        "the hit test outside": found["outside"] == {},
        "files without a dialog": seen["files"]["no dialog"] == {"answered": False},
        "files of an open dialog": seen["files"]["open dialog"] == {"answered": True},
        "the page reads the files": seen["files"]["chosen"] == ["one.txt", "two.txt"],
        "a trusted change event": seen["files"]["change"] == ["change", "file", True],
        "the page below a dialog is not the active one": (seen["files"]["heard below it"], seen["files"]["heard"]) == (
            ["blur"], ["blur", "focus", "change"]),
        "a picker nobody answers is closed as by a person": seen["files"]["picker"] == ["AbortError", True, "blur", "focus"],
    }
    return problems + [name for name, passed in checks.items() if not passed]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        seen = run(args.exe or common.dev_exe(), route, args.out.resolve())
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "elements.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
