"""The page methods of `lbc/1` (`pages.*`, WU-B4-08) and the page events, asked the service's way on an
offscreen context of a gateway route.

Pass: every way of waiting ends, a page opened from an empty tab has the keyboard and gets the first key; history goes
back and forward and says when it cannot, a failed and a slow load are told apart; tabs open, activate and close with
their events; the window takes the asked size and the page sees it; a picture holds the page's own pixels at the
screen's density, of a tab in the background too; the PDF is one. A tab in the background loads to its end though its
icon lies in another file: Chrome holds the `load` of such a page back until it is shown.

Usage: python engine/build/pages_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b402"
COLOUR = [10, 120, 200]
SITE = {f"/{name}": f"""<!doctype html><meta charset="utf-8"><title>{name}</title>
<style>html {{ background: rgb({", ".join(map(str, COLOUR))}) }}</style><p>{name}</p>""".encode()
        for name in ("first", "second", "third")}
SITE["/slow"] = b"<!doctype html><title>slow</title>"
SITE["/file"] = b"a file to download"
SITE["/keys"] = b"<!doctype html><title>keys</title><script>let keys = 0; onkeydown = () => { keys += 1; };</script>"
SITE["/icon"] = b"""<!doctype html><title>icon</title>
<svg width="20" height="20"><use href="/icons.svg#dot"></use></svg><iframe src="/icon-inside"></iframe>"""
SITE["/icon-inside"] = b'<!doctype html><svg width="20" height="20"><use href="/icons.svg#dot"></use></svg>'
SITE["/icons.svg"] = (b'<svg xmlns="http://www.w3.org/2000/svg"><symbol id="dot" viewBox="0 0 9 9">'
                      b'<circle r="4"/></symbol></svg>')
WAITS = ("commit", "dom_content_loaded", "load", "network_idle")
SIZE = (900, 700)
CLIP = {"x": 20, "y": 200, "width": 100, "height": 50}
MAGIC = {"png": b"\x89PNG", "jpeg": b"\xff\xd8\xff", "webp": b"RIFF"}
# The colour in the middle of a picture, read by the page itself: [red, green, blue].
PIXEL = """(async () => {{
  const bytes = Uint8Array.from(atob("{data}"), (c) => c.charCodeAt(0));
  const image = await createImageBitmap(new Blob([bytes]));
  const canvas = new OffscreenCanvas(image.width, image.height).getContext("2d");
  canvas.drawImage(image, 0, 0);
  return [...canvas.getImageData(image.width / 2, image.height / 2, 1, 1).data].slice(0, 3);
}})()"""


class Browser:
    """The host's only context, asked by method."""

    def __init__(self, host: Host):
        self.host = host

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, **params}, timeout=60)

    def refusal(self, method: str, **params) -> str | None:
        """The kind of the error, None when the call succeeded."""
        try:
            self.ask(method, **params)
        except EngineError as error:
            return error.kind
        return None

    def evaluate(self, page: str, expression: str):
        return self.ask("script.evaluate", page=page, expression=expression, world="main")["value"]

    def event(self, name: str, page: str) -> dict:
        return self.host.wait_event(name, 20, lambda params: params["page"] == page or (
            isinstance(params["page"], dict) and params["page"]["id"] == page))


def navigation(browser: Browser, site: Pages, page: str) -> dict:
    def path(result: dict) -> str:
        return result["page"]["url"].removeprefix(site.url(""))

    waits = {}
    for wait in WAITS:
        result = browser.ask("pages.navigate", page=page, url=site.url("/first"), wait=wait)
        waits[wait] = [path(result), result.get("status")]
    browser.ask("pages.navigate", page=page, url=site.url("/second"))
    seen = {"waits": waits,
            "back": path(browser.ask("pages.back", page=page)),
            "forward": path(browser.ask("pages.forward", page=page)),
            "no later entry": browser.refusal("pages.forward", page=page)}
    asked = len([r for r in site.requests if r["path"] == "/second"])
    browser.ask("pages.reload", page=page, ignore_cache=True)
    seen["reloads"] = len([r for r in site.requests if r["path"] == "/second"]) - asked
    seen["slow load"] = browser.refusal("pages.navigate", page=page, url=site.url("/slow"), timeout_ms=300)
    seen["failed load"] = browser.refusal("pages.navigate", page=page, url="http://127.0.0.1:1/")
    seen["a download"] = browser.refusal("pages.navigate", page=page, url=site.url("/file"), timeout_ms=10000)
    browser.ask("pages.navigate", page=page, url=site.url("/first"))
    return seen


def keyboard(browser: Browser, site: Pages) -> dict:
    """An empty tab's keyboard belongs to the address bar until an address is opened; Chrome drops keys before the
    first paint."""
    page = browser.ask("pages.open")["id"]
    browser.ask("pages.navigate", page=page, url=site.url("/keys"))
    browser.ask("input.key", page=page, event={"action": "press", "code": "KeyA"})
    seen = {"focus": browser.evaluate(page, "document.hasFocus()"), "keys": browser.evaluate(page, "keys")}
    browser.ask("pages.close", page=page)
    return seen


def tabs(browser: Browser, site: Pages, first: str) -> dict:
    def listed() -> list[str]:
        return [page["id"] for page in browser.ask("pages.list")["pages"] if not active or page["active"]]

    active = False
    opened = browser.ask("pages.open", url=site.url("/third"), background=True)
    page = opened["id"]
    seen = {"opened": [opened["title"], opened["active"]],
            "background picture": pixel(browser, first, browser.ask("pages.screenshot", page=page)["data"])}
    events = [browser.event("page.created", page)["page"]["id"], browser.event("page.navigated", page)["url"],
              browser.event("page.title", page)["title"], browser.event("page.loaded", page)["url"]]
    seen["events"] = events == [page, site.url("/third"), "third", site.url("/third")] or events
    seen["listed"] = listed() == [first, page]
    seen["activated"] = browser.ask("pages.activate", page=page)["active"]
    active = True
    seen["active one"] = listed() == [page]
    browser.ask("pages.close", page=page)
    browser.event("page.closed", page)
    active = False
    seen["left"] = listed() == [first]
    seen["closed page"] = browser.refusal("pages.activate", page=page)
    seen["hidden icon"] = browser.refusal("pages.open", url=site.url("/icon"), background=True, wait="load",
                                          timeout_ms=5000)
    return seen


def pixel(browser: Browser, page: str, data: str) -> list[int]:
    return browser.evaluate(page, PIXEL.format(data=data))


def pictures(browser: Browser, page: str, out: Path) -> dict:
    whole = browser.ask("pages.screenshot", page=page)
    clip = browser.ask("pages.screenshot", page=page, clip=CLIP)
    files = {}
    for kind, magic in MAGIC.items():
        file = out / f"page.{kind}"
        answer = browser.ask("pages.screenshot", page=page, format=kind, to={"file": str(file)})
        files[kind] = file.read_bytes().startswith(magic) and answer["path"] == str(file) and "data" not in answer
    return {"size": [whole["width"], whole["height"]], "colour": pixel(browser, page, whole["data"]),
            "clip size": [clip["width"], clip["height"]], "clip colour": pixel(browser, page, clip["data"]),
            "files": files,
            "clip outside": browser.refusal("pages.screenshot", page=page, clip={**CLIP, "x": 9000})}


def printed(browser: Browser, page: str, out: Path) -> dict:
    inline = browser.ask("pages.pdf", page=page, print_background=True)
    data = base64.b64decode(inline["data"])
    file = out / "page.pdf"
    browser.ask("pages.pdf", page=page, landscape=True, to={"file": str(file)})
    return {"inline": data.startswith(b"%PDF") and inline["size_bytes"] == len(data),
            "file": file.read_bytes().startswith(b"%PDF")}


def run(exe: Path, route: Route, out: Path) -> dict:
    site = Pages(SITE, {"/file": {"Content-Disposition": "attachment; filename=file.bin"}})
    site.delays["/slow"] = 3
    host = Host(exe, work_folder("lb-pages-"), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.profile_dir, [site.url("/first")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        host.wait_event("page.loaded", 30)
        browser = Browser(host)
        seen = {"navigation": navigation(browser, site, page), "keyboard": keyboard(browser, site),
                "tabs": tabs(browser, site, page)}
        seen["window"] = browser.ask("pages.resize", page=page, width=SIZE[0], height=SIZE[1])
        time.sleep(1)
        seen["page sees"] = browser.evaluate(page, "[outerWidth, outerHeight, innerWidth, innerHeight]")
        seen["density"] = browser.evaluate(page, "devicePixelRatio")
        return {**seen, "pictures": pictures(browser, page, out), "pdf": printed(browser, page, out)}
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    window, density, pictures_ = seen["window"], seen["density"], seen["pictures"]
    sizes = [window.get(key) for key in ("width", "height", "inner_width", "inner_height")]
    wanted = {
        "navigation": {"waits": {wait: ["/first", 200] for wait in WAITS}, "back": "/first", "forward": "/second",
                       "no later entry": "invalid_state", "reloads": 1, "slow load": "timeout",
                       "failed load": "navigation_failed", "a download": "navigation_failed"},
        "keyboard": {"focus": True, "keys": 1},
        "tabs": {"opened": ["third", False], "background picture": COLOUR, "events": True, "listed": True,
                 "activated": True, "active one": True, "left": True, "closed page": "not_found",
                 "hidden icon": None},
        "pictures": {"size": [round(side * density) for side in sizes[2:]], "colour": COLOUR,
                     "clip size": [round(CLIP[side] * density) for side in ("width", "height")],
                     "clip colour": COLOUR, "files": dict.fromkeys(MAGIC, True), "clip outside": "invalid_params"},
        "pdf": {"inline": True, "file": True},
    }
    found = [f"{group}, {name}: {seen[group].get(name)!r} instead of {value!r}"
             for group, values in wanted.items() for name, value in values.items() if seen[group].get(name) != value]
    if tuple(sizes[:2]) != SIZE:
        found.append(f"window: {sizes[:2]} instead of {list(SIZE)}")
    if seen["page sees"] != sizes:
        found.append(f"window: the page sees {seen['page sees']}, the engine says {sizes}")
    return found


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
    (args.out / "pages.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
