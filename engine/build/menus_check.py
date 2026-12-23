"""The browser's own windows in front of an offscreen page (WU-B4-02): the context menu, the suggestions of a text field
and the popup of an extension are in the page's frames (`frames.open`) and take native input of `lbc/1`.

Pass: a right click shows the menu, "Reload" picked with the mouse reloads the page, Escape and a press beside the menu
close it, the page gets that press and nothing the menu took; a value typed and sent before is suggested in its field
and picked with the mouse; an extension's popup is shown, gets a press of its own and closes with a press on the page;
nothing appears on the desktop meanwhile.

Usage: python engine/build/menus_check.py --out <folder> [--exe <chrome.exe>]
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
from lbc_host import Host, Route
from offscreen_popups import on_screen
from ring_picture import RingPicture, newest
from tracer_check import MODEL

PROFILE = "00000000-0000-4000-8000-00000000b423"
PAGE_COLOUR, EXTENSION_COLOUR = [10, 90, 200], [200, 30, 90]
# The field is at a fixed place, so no step needs the layout. Every press the page sees is posted.
PAGE = b"""<!doctype html><meta charset="utf-8"><title>menus</title>
<style>html{background:#0a5ac8}#f{position:absolute;left:20px;top:20px;width:240px;height:30px;box-sizing:border-box}</style>
<form action="/"><input id="f" name="nickname"></form><script>
const post = (o) => fetch("/report", {method: "POST", body: JSON.stringify(o)});
for (const type of ["mousedown", "contextmenu"])
  addEventListener(type, (e) => post({type, x: e.clientX, y: e.clientY, trusted: e.isTrusted}), true);
addEventListener("hashchange", () => post({type: "extension", said: location.hash.slice(1)}));
addEventListener("input", (e) => post({type: "input", value: e.target.value}), true);
post({type: "ready"});
</script>"""
# The extension opens its popup when the page asks for it by its address; the popup answers the same way.
MANIFEST = {"manifest_version": 3, "name": "Menus check", "version": "1.0", "permissions": ["tabs"],
            "action": {"default_popup": "popup.html"}, "background": {"service_worker": "worker.js"}}
WORKER = """chrome.tabs.onUpdated.addListener((id, change) => {
  if (change.url?.endsWith("#open")) chrome.action.openPopup();
});
"""
POPUP = """<!doctype html><meta charset="utf-8">
<style>body{margin:0;width:240px;height:160px;background:#c81e5a}</style><script src="popup.js"></script>
"""
POPUP_SCRIPT = """const say = async (what) => {
  const [tab] = await chrome.tabs.query({active: true, currentWindow: true});
  chrome.tabs.update(tab.id, {url: tab.url.split("#")[0] + "#" + what});
};
addEventListener("load", () => say("shown"));
addEventListener("mousedown", () => say("pressed"));
"""

MENU_AT = (400, 300)
# "Reload" is the third entry: 28 px high here, 24 to 32 in other looks of Chrome, all of them at this distance.
RELOAD_AT = (MENU_AT[0] + 40, MENU_AT[1] + 78)
BESIDE = (300, 700)
FIELD_AT = (120, 35)
# The first suggestion, below the field.
SUGGESTION_AT = (90, 80)
WORD = "Luzarix"
SETTLE_SECONDS = 1.5
STEP_SECONDS = 0.8


def write_extension(folder: Path) -> Path:
    folder.mkdir(parents=True)
    files = {"manifest.json": json.dumps(MANIFEST), "worker.js": WORKER, "popup.html": POPUP, "popup.js": POPUP_SCRIPT}
    for name, text in files.items():
        (folder / name).write_text(text, encoding="utf-8")
    return folder


def is_colour(seen: list[int], wanted: list[int]) -> bool:
    return all(abs(a - b) <= 8 for a, b in zip(seen, wanted, strict=True))


def middle_of(picture: RingPicture, colour: list[int], step: int = 8) -> tuple[int, int] | None:
    """The middle of what has this colour; None when nothing has."""
    found = [(x, y) for y in range(0, picture.height, step) for x in range(0, picture.width, step)
             if is_colour(picture.pixel(x, y), colour)]
    if not found:
        return None
    xs, ys = [x for x, _ in found], [y for _, y in found]
    return (min(xs) + max(xs)) // 2, (min(ys) + max(ys)) // 2


class Stage:
    """The page on its context: input into it, its frames, what it posted, windows seen on the desktop."""

    def __init__(self, host: Host, pages: Pages, page: str):
        self.host, self.pages, self.page = host, pages, page
        self.on_desktop: list[dict] = []
        self.frames = self.ask("frames.open", kind="ring")

    def ask(self, method: str, **params):
        return self.host.call(method, {"profile": PROFILE, "page": self.page, **params}, timeout=30)

    def settle(self) -> None:
        time.sleep(STEP_SECONDS)
        self.on_desktop += on_screen(self.host)

    def click(self, at: tuple[int, int], button: str = "left") -> None:
        self.ask("input.mouse", event={"action": "click", "x": at[0], "y": at[1], "button": button, "click_count": 1})
        self.settle()

    def press(self, code: str) -> None:
        self.ask("input.key", event={"action": "press", "code": code})

    def picture(self) -> RingPicture:
        return newest(self.frames["name"], int(self.frames["size_bytes"]))

    def covered(self, at: tuple[int, int]) -> bool:
        """Something else than the page's plain colour is there in the frame."""
        return not is_colour(self.picture().pixel(*at), PAGE_COLOUR)

    def reports(self, kind: str) -> list[dict]:
        return [report for report in self.pages.reports if report.get("type") == kind]

    def pressed_at(self) -> list[list[int]]:
        return [[report["x"], report["y"]] for report in self.reports("mousedown") if report["trusted"]]


def menu(stage: Stage) -> dict:
    seen = {"before the menu": stage.covered(RELOAD_AT)}
    stage.click(MENU_AT, "right")
    seen["the menu"] = stage.covered(RELOAD_AT)
    loaded = len(stage.reports("ready"))
    stage.click(RELOAD_AT)
    time.sleep(SETTLE_SECONDS)
    seen["reloaded"] = len(stage.reports("ready")) - loaded
    seen["after an entry"] = stage.covered(RELOAD_AT)
    stage.click(MENU_AT, "right")
    seen["the menu again"] = stage.covered(RELOAD_AT)
    stage.press("Escape")
    stage.settle()
    seen["after Escape"] = stage.covered(RELOAD_AT)
    stage.click(MENU_AT, "right")
    seen["the third menu"] = stage.covered(RELOAD_AT)
    stage.click(BESIDE)
    seen["after a press beside"] = stage.covered(RELOAD_AT)
    seen["presses of the page"] = stage.pressed_at()
    return seen


def suggestions(stage: Stage) -> dict:
    stage.click(FIELD_AT)
    for letter in WORD.upper():
        stage.press(f"Key{letter}")
    stage.press("Enter")
    time.sleep(SETTLE_SECONDS)
    seen = {"before the suggestions": stage.covered(SUGGESTION_AT)}
    stage.click(FIELD_AT)
    if not stage.covered(SUGGESTION_AT):
        stage.press("ArrowDown")
        stage.settle()
    seen["the suggestions"] = stage.covered(SUGGESTION_AT)
    typed = len(stage.reports("input"))
    stage.click(SUGGESTION_AT)
    seen["suggested"] = [report["value"].lower() for report in stage.reports("input")[typed:]]
    seen["after a suggestion"] = stage.covered(SUGGESTION_AT)
    return seen


def extension(stage: Stage) -> dict:
    stage.ask("script.evaluate", expression="void (location.hash = 'open')", world="main")
    time.sleep(SETTLE_SECONDS)
    stage.settle()
    middle = middle_of(stage.picture(), EXTENSION_COLOUR)
    seen: dict = {"the extension's popup": middle}
    if middle:
        stage.click(middle)
        stage.click(BESIDE)
        seen["after a press on the page"] = middle_of(stage.picture(), EXTENSION_COLOUR)
    seen["the extension said"] = [report["said"] for report in stage.reports("extension")]
    return seen


def run(exe: Path, route: Route, out: Path) -> dict:
    pages = Pages({"/": PAGE})
    # The host's processes are told by this folder's name.
    folder = Path(tempfile.mkdtemp(prefix="lb-menus-"))
    added = write_extension(folder.with_name(f"{folder.name}-extension"))
    host = Host(exe, folder, ["--luzarix-window=offscreen", f"--load-extension={added}"], route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        pages.wait(1, 30)
        time.sleep(SETTLE_SECONDS)
        stage = Stage(host, pages, page)
        seen = {**menu(stage), **suggestions(stage), **extension(stage)}
        return {**seen, "on the desktop": stage.on_desktop}
    finally:
        host.stop()
        pages.close()
        (out / "events.json").write_text(json.dumps(pages.reports, indent=1), encoding="utf-8")


def failures(seen: dict) -> list[str]:
    checks = {
        "the menu is in the frames": not seen["before the menu"] and seen["the menu"] and seen["the menu again"],
        "an entry picked with the mouse does its work": seen["reloaded"] == 1,
        "an entry closes the menu": not seen["after an entry"],
        "Escape closes the menu": not seen["after Escape"],
        "a press beside closes the menu": seen["the third menu"] and not seen["after a press beside"],
        # Three right clicks and the press beside the menu; the one on the entry was the menu's.
        "the page gets its own presses only": seen["presses of the page"] == [[*MENU_AT]] * 3 + [[*BESIDE]],
        "the suggestions are in the frames": not seen["before the suggestions"] and seen["the suggestions"],
        "a suggestion is taken with the mouse": WORD.lower() in seen["suggested"],
        "a suggestion closes the list": not seen["after a suggestion"],
        "the extension's popup is in the frames": bool(seen["the extension's popup"]),
        "it gets its own presses": seen["the extension said"] == ["open", "shown", "pressed"],
        "a press on the page closes it": seen.get("after a press on the page", True) is None,
        "nothing on the desktop": not seen["on the desktop"],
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
        seen = run(args.exe or common.dev_exe(), route, args.out)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "menus.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
