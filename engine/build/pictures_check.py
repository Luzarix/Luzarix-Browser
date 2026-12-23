"""Pictures beyond the viewport's own (WU-B5-05): `pages.screenshot` with `full_page` and `pages.marked`, asked the
service's way on an offscreen context of a gateway route.

Pass: the picture of the whole document has its size at the screen's density and the colours of its top, its end and a
frame of another site far below the viewport, white where the page paints nothing; the page saw no resize, scroll or
change of visibility and keeps its scroll position; a tab in the background gives one too; a marked picture has a pixel
for each CSS pixel, a frame and a label at each mark, and the page's own colours between them.

Usage: python engine/build/pictures_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL

PROFILE = "00000000-0000-4000-8000-00000000b505"
HEIGHT = 5000
TOP, END, FRAME, WHITE = [200, 30, 30], [30, 30, 200], [20, 160, 60], [255, 255, 255]
FRAME_AT = 3000
SCROLL = 700
PAGE = f"""<!doctype html><meta charset="utf-8"><title>long</title><style>
body {{ margin: 0; height: {HEIGHT}px; position: relative }} div, iframe {{ position: absolute; left: 0; border: 0;
width: 300px; height: 200px }} #top {{ top: 0; background: rgb({",".join(map(str, TOP))}) }}
#end {{ bottom: 0; background: rgb({",".join(map(str, END))}) }} iframe {{ top: {FRAME_AT}px }}</style>
<div id="top"></div><iframe id="frame"></iframe><div id="end"></div><script>
const seen = [];
for (const name of ["resize", "scroll"]) addEventListener(name, () => seen.push(name));
document.addEventListener("visibilitychange", () => seen.push("visibility"));
const frame = document.getElementById("frame");
frame.src = new URLSearchParams(location.search).get("other") + "/frame.html";
frame.onload = () => fetch("/report", {{method: "POST", body: "{{}}"}});
</script>""".encode()
INNER = f"""<!doctype html><style>html {{ background: rgb({",".join(map(str, FRAME))}) }}</style>""".encode()
MARKS = [{"label": "f0:n5", "box": {"x": 40, "y": 60, "width": 120, "height": 40}},
         {"label": "f0:n6", "box": {"x": 200, "y": 60, "width": 60, "height": 40}}]
# The size of a picture and its colours at points [x, y], read by the page itself.
COLOURS = """(async () => {{
  const bytes = Uint8Array.from(atob("{data}"), (c) => c.charCodeAt(0));
  const image = await createImageBitmap(new Blob([bytes]));
  const canvas = new OffscreenCanvas(1, 1).getContext("2d");
  const colour = ([x, y]) => {{
    canvas.drawImage(image, -x, -y);
    return [...canvas.getImageData(0, 0, 1, 1).data].slice(0, 3);
  }};
  return {{size: [image.width, image.height], colours: {points}.map(colour)}};
}})()"""


class Page:
    def __init__(self, host: Host, page: str):
        self.host, self.page = host, page

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.page, **params}, timeout=90)

    def evaluate(self, expression: str):
        return self.ask("script.evaluate", expression=expression, world="main")["value"]

    def colours(self, picture: dict, points: list[list[int]]) -> dict:
        read = self.evaluate(COLOURS.format(data=picture["data"], points=json.dumps(points)))
        return {"said": [picture["width"], picture["height"]], **read}


def whole(page: Page, out: Path) -> dict:
    page.evaluate(f"scrollTo(0, {SCROLL})")
    time.sleep(1)
    page.evaluate("void (seen.length = 0)")
    density = page.evaluate("devicePixelRatio")
    width = page.evaluate("document.documentElement.scrollWidth")
    points = [[round(x * density), round(y * density)]
              for x, y in ((100, 100), (100, FRAME_AT + 100), (100, HEIGHT - 100), (100, 1000))]
    picture = page.ask("pages.screenshot", full_page=True)
    time.sleep(1)
    after = {"seen": page.evaluate("seen"), "scroll": page.evaluate("scrollY")}
    (out / "whole.png").write_bytes(base64.b64decode(picture["data"]))
    return {**page.colours(picture, points), **after, "wanted": [round(width * density), round(HEIGHT * density)]}


def marked(page: Page, out: Path) -> dict:
    page.evaluate("scrollTo(0, 0)")
    time.sleep(1)
    picture = page.ask("pages.marked", marks=MARKS, format="png")
    (out / "marked.png").write_bytes(base64.b64decode(picture["data"]))
    first, second = (mark["box"] for mark in MARKS)
    points = [[first["x"], first["y"] + 20], [second["x"], second["y"] + 20], [first["x"] + 1, first["y"] - 3],
              [first["x"] + 60, first["y"] + 20], [180, first["y"] + 20]]
    return {**page.colours(picture, points), "wanted": page.evaluate("[innerWidth, innerHeight]")}


def run(exe: Path, route: Route, out: Path) -> dict:
    site = Pages({"/": PAGE, "/frame.html": INNER, "/plain.html": b"<!doctype html><title>plain</title>"})
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-pictures-")), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        address = site.url(f"/?other=http://localhost:{site.server.server_port}")
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [address], restore_session=False)
        page = Page(host, host.wait_event("page.created", 30)["page"]["id"])
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")
        seen = {"whole": whole(page, out), "marked": marked(page, out)}
        page.ask("pages.open", url=site.url("/plain.html"), wait="load")
        behind = page.ask("pages.screenshot", full_page=True, format="webp")
        return {**seen, "behind": [behind["format"], behind["width"], behind["height"]]}
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    page, marks = seen["whole"], seen["marked"]
    frame, other, label, inside, between = marks["colours"]
    checks = {
        "the whole document": page["size"] == page["said"] == page["wanted"],
        "top, frame of another site, end and white": page["colours"] == [TOP, FRAME, END, WHITE],
        "the page noticed nothing": page["seen"] == [] and page["scroll"] == SCROLL,
        "a tab in the background": seen["behind"] == ["webp", *page["wanted"]],
        "a pixel for each CSS pixel": marks["size"] == marks["said"] == marks["wanted"],
        "a frame at each mark": TOP not in (frame, other) and frame != other,
        "a label at its frame": label == frame,
        "the page between the marks": inside == between == TOP,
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
        seen = run(args.exe or common.dev_exe(), route, args.out.resolve())
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "pictures.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
