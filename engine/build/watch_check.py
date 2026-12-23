"""`tracer.watch` (WU-B5-03): the engine tells, at a limited rate, that a page changed, on an offscreen context of a
gateway route.

Pass: a change of the DOM, of a style and of the scroll position is told, also inside a frame of another site; a page
at rest is silent; many changes at once are told at most once per interval; each event carries a higher revision; a new
document is told; a closed watch is silent; the page's own scripts see nothing of it.

Usage: python engine/build/watch_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route
from tracer_check import MODEL

PROFILE = "00000000-0000-4000-8000-00000000b503"
INTERVAL_MS = 400
PAGE = b"""<!doctype html><meta charset="utf-8"><title>watch</title><style>body{height:3000px}.on{color:red}</style>
<p id="text">text</p><iframe id="frame" style="width:200px;height:80px"></iframe><script>
document.getElementById("frame").src = new URLSearchParams(location.search).get("other") + "/inner.html";
document.getElementById("frame").onload = () => fetch("/report", {method: "POST", body: "{}"});
const text = document.getElementById("text");
const changes = {
  dom: () => text.append(" more"),
  style: () => text.classList.toggle("on"),
  scroll: () => scrollBy(0, 40),
  frame: () => document.getElementById("frame").contentWindow.postMessage("change", "*"),
  storm: () => { let left = 60; const id = setInterval(() => { text.append("."); if (!--left) clearInterval(id); }, 25); },
};
</script>"""
INNER = b"""<!doctype html><p id="ad">ad</p><script>onmessage = () => document.getElementById("ad").append("!")</script>"""


class Watched:
    def __init__(self, host: Host, page: str):
        self.host, self.page = host, page

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.page, **params}, timeout=60)

    def events(self, seconds: float) -> list[int]:
        """The revisions told within `seconds`."""
        revisions, end = [], time.monotonic() + seconds
        while (left := end - time.monotonic()) > 0:
            try:
                revisions.append(self.host.wait_event("tracer.changed", left)["revision"])
            except TimeoutError:
                break
        return revisions

    def after(self, change: str, seconds: float = 1.5) -> list[int]:
        self.ask("script.evaluate", expression=f"void changes.{change}()", world="main")
        return self.events(seconds)


def play(page: Watched, second: str) -> dict:
    watch = page.ask("tracer.watch", min_interval_ms=INTERVAL_MS)["watch"]
    page.events(1.5)
    seen: dict = {"at rest": page.events(3)}
    for change in ("dom", "style", "scroll", "frame"):
        seen[change] = page.after(change)
    seen["storm"] = page.after("storm", 3)
    page.ask("pages.navigate", url=second, wait="load")
    seen["new document"] = page.events(1.5)
    page.ask("tracer.unwatch", watch=watch)
    page.ask("script.evaluate", expression="document.body.append('x')", world="main")
    seen["closed"] = page.events(1.5)
    try:
        page.ask("tracer.unwatch", watch=watch)
    except EngineError as error:
        seen["closed twice"] = error.kind
    return seen


def run(exe: Path, route: Route) -> dict:
    site = Pages({"/": PAGE, "/inner.html": INNER, "/second.html": b"<!doctype html><title>second</title><p>second"})
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-watch-")), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        other = f"http://localhost:{site.server.server_port}"
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [site.url(f"/?other={other}")],
                  restore_session=False)
        page = Watched(host, host.wait_event("page.created", 30)["page"]["id"])
        if not site.wait(1, 30):
            raise SystemExit("the page did not load")
        return play(page, site.url("/second.html"))
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    told = [revision for value in seen.values() if isinstance(value, list) for revision in value]
    checks = {f"a change is told: {name}": bool(seen[name])
              for name in ("dom", "style", "scroll", "frame", "new document")}
    checks |= {
        "a page at rest is silent": seen["at rest"] == [],
        # 60 changes in 1.5 s: at most one event per interval, and the first one at once.
        "many changes are told together": 2 <= len(seen["storm"]) <= 1500 / INTERVAL_MS + 2,
        "revisions grow": told == sorted(set(told)),
        "a closed watch is silent": seen["closed"] == [],
        "an unknown watch": seen.get("closed twice") == "not_found",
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
        seen = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "watch.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
