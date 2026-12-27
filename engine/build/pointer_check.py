"""The movement of the API's mouse as a page reads it (`getCoalescedEvents()`), on an offscreen context whose screen is
scaled to 125 %: a schedule moves over every pixel of a way at 125 Hz.

Pass: the places are 8 ms apart as those of a mouse (a timer of 15.6 ms would give two at one moment), and they are
pixels of the screen, not only the ones a whole CSS pixel falls on; the press is where the way ended, as late after it
and as long as asked, although the page floods the browser with history entries just then (behind those the press would
come late and end at once: no finger is that quick).

Usage: python engine/build/pointer_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import statistics
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b408"
SCALE = 1.25
START, STEPS, EVERY_MS, PAUSE_MS, HOLD_MS = (101, 151), 250, 8, 120, 90
PAGE = b"""<!doctype html><meta charset="utf-8"><title>pointer</title><body style="margin:0;height:600px"><script>
window.places = []; window.presses = [];
const place = (e) => [e.timeStamp, e.clientX * devicePixelRatio, e.clientY * devicePixelRatio];
let flooded = false;
const flood = () => {
  flooded = true;
  const { history } = document.body.appendChild(document.createElement("iframe")).contentWindow;
  for (let i = 0; i < 200; i++) history.replaceState({ i }, "");
};
addEventListener("pointermove", (e) => {
  places.push(...e.getCoalescedEvents().map(place));
  if (!flooded && places.at(-1)[1] > NEAR_THE_END) flood();
});
for (const type of ["pointerdown", "pointerup"]) addEventListener(type, (e) => presses.push([type, ...place(e)]));
addEventListener("load", () => fetch("/report", {method: "POST", body: JSON.stringify(devicePixelRatio)}));
</script>""".replace(b"NEAR_THE_END", str(START[0] + STEPS - 6).encode())


def scaled_model() -> dict:
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    screen = model["device"]["screens"][0]
    for name in ("width", "height", "avail_width", "avail_height"):
        screen[name] = round(screen[name] / SCALE)
    screen["dpr"] = SCALE
    return model


def way() -> list[tuple[int, int]]:
    """Pixel by pixel to the right, and one down with every second."""
    return [(START[0] + step, START[1] + step // 2) for step in range(STEPS)]


def schedule() -> list[dict]:
    def event(at_ms: int, action: str, pixel: tuple[int, int]) -> dict:
        return {"at_ms": at_ms, "event": {"kind": "mouse", "action": action, "button": "left",
                                          "x": pixel[0] / SCALE, "y": pixel[1] / SCALE}}
    pixels = way()
    end = STEPS * EVERY_MS + PAUSE_MS
    return [*(event(step * EVERY_MS, "move", pixel) for step, pixel in enumerate(pixels, 1)),
            event(end, "down", pixels[-1]), event(end + HOLD_MS, "up", pixels[-1])]


def play(exe: Path, route: Route) -> dict:
    pages, host = Pages({"/": PAGE}), Host(exe, work_folder("lb-pointer-"), route=route)
    try:
        host.start()
        host.open(PROFILE, scaled_model(), host.profile_dir, [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not pages.wait(1, 30):
            raise SystemExit("the page did not load")
        time.sleep(1)
        at = {"profile": PROFILE, "page": page}
        host.call("input.schedule", {**at, "events": schedule()}, timeout=60)
        time.sleep(0.5)
        answer = host.call("script.evaluate", {**at, "expression": "JSON.stringify({places, presses})", "world": "main"})
        return {"scale": pages.reports[0], **json.loads(answer["value"])}
    finally:
        host.stop()
        pages.close()


def failures(seen: dict) -> list[str]:
    places = seen["places"]
    gaps = [later[0] - place[0] for place, later in zip(places, places[1:])]
    if len(gaps) < STEPS / 2:
        return [f"the page saw {len(places)} places of {STEPS}"]
    met = {(round(x), round(y)) for _, x, y in places}
    end, presses = way()[-1], {kind: (at, round(x), round(y)) for kind, at, x, y in seen["presses"]}
    down, up = presses.get("pointerdown", (0, 0, 0)), presses.get("pointerup", (0, 0, 0))
    checks = {
        "the screen is scaled": seen["scale"] == SCALE,
        # Windows drops the places a busy window comes too late for, so some may be missing.
        "places are 8 ms apart": 6 <= statistics.median(gaps) <= 10 and sum(gap < 2 for gap in gaps) < len(gaps) / 10,
        "places are pixels of the way": met <= set(way()),
        "every kind of pixel is met": {x % 5 for x, _ in met} == set(range(5)),
        "the press is where the way ended": down[1:] == end and up[1:] == end,
        "the press waits as asked": -30 < down[0] - places[-1][0] - PAUSE_MS < 60,
        "the press lasts as asked": -5 < up[0] - down[0] - HOLD_MS < 60,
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
        seen = play(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "pointer.json").write_text(json.dumps({"failures": problems, **seen}), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(seen['places'])} places, {len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
