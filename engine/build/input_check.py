"""Native input of an offscreen page over `lbc/1` (spike A-03, WU-B4-06), the service's way: a context on a gateway
route opens a page served from memory, and the check sends `input.mouse`, `input.key`, `input.wheel` and `input.text`
(clicks with click counts, the right and middle buttons, wheel, keys by the model's keyboard layout, committed text in
Chinese and Russian). The page logs every event with the time its handler ran; each call's send time against the first
handler after it gives the API-to-page latency. Contexts with a Russian and a French keyboard in their models type by
the same kind of key codes; another one types the way the service does: keys go down and up by the character they give.

Pass: every event trusted; the text area holds what was typed in each layout and by characters, Shift being a key of
its own there; AltGr and the dead keys of the French layout and the keys of an input method come as from a real
keyboard; the wheel scrolled; the click, the double click, the right and the middle button reached the target, a click
with Control held says so; `page.cursor` tells the cursor over the text area and over the target; no engine window on
the desktop; input that comes before the first paint waits for it (`input_early.py`), and no kind of page holds it up
(`input_pages.py`).

Usage: python engine/build/input_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
import input_early
import input_pages
import input_methods
from engine_session import Pages, processes, top_level_windows
from input_layouts import STEPS_FR, TYPED_FR, by_value, document, french_checks, key
from lbc_host import Host, Route
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a03a"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>input</title>
<style>body{margin:0;font:16px Arial}#t{position:absolute;left:20px;top:20px;width:400px;height:80px}
#z{position:absolute;left:300px;top:200px;width:300px;height:200px;background:#cde;overflow:auto;cursor:pointer}
#z div{height:1200px}</style><textarea id="t"></textarea><div id="z"><div id="d">target</div></div><script>
const log = [];
const at = () => performance.timeOrigin + performance.now();
const record = (e, extra) => log.push(Object.assign({type: e.type, trusted: e.isTrusted, t: at()}, extra));
for (const type of ["pointerdown", "pointerup", "mousedown", "mouseup", "click", "dblclick", "contextmenu",
                    "auxclick"]) {
  addEventListener(type, (e) => record(e, {detail: e.detail, button: e.button, buttons: e.buttons, ctrl: e.ctrlKey,
                                           x: e.clientX, y: e.clientY, target: e.target.id}), true);
}
for (const type of ["pointermove", "mousemove", "pointerover", "mouseover", "pointerenter"]) {
  addEventListener(type, (e) => record(e, {x: e.clientX, y: e.clientY}), true);
}
addEventListener("wheel", (e) => record(e, {deltaX: e.deltaX, deltaY: e.deltaY, deltaMode: e.deltaMode}), true);
for (const type of ["keydown", "keypress", "keyup"]) {
  addEventListener(type, (e) => record(e, {code: e.code, key: e.key, keyCode: e.keyCode, shift: e.shiftKey,
                                           ctrl: e.ctrlKey, altGraph: e.getModifierState("AltGraph"),
                                           repeat: e.repeat, composing: e.isComposing}), true);
}
for (const type of ["compositionstart", "compositionupdate", "compositionend"]) {
  addEventListener(type, (e) => record(e, {data: e.data}), true);
}
addEventListener("beforeinput", (e) => record(e, {inputType: e.inputType, data: e.data, composing: e.isComposing}),
                 true);
addEventListener("input", (e) => record(e, {inputType: e.inputType, data: e.data, composing: e.isComposing}), true);
addEventListener("contextmenu", (e) => e.preventDefault());
const text = document.getElementById("t");
window.report = () => JSON.stringify({log, value: text.value, selected: [text.selectionStart, text.selectionEnd],
                                      scrollTop: document.getElementById("z").scrollTop});
fetch("/report", {method: "POST", body: JSON.stringify({ready: true})});
</script>"""

TEXT_AT = {"x": 120, "y": 60}
TARGET_AT = {"x": 450, "y": 300}


def mouse(action: str, at: dict, button: str = "left", count: int = 1, *modifiers: str) -> tuple[str, dict]:
    return "input.mouse", {"event": {"action": action, **at, "button": button, "click_count": count,
                                     "modifiers": list(modifiers)}}


STEPS_EN = [
    mouse("click", TEXT_AT),
    key("KeyH", "shift"), key("KeyI"), key("Space"),                                    # "Hi "
    ("input.text", {"text": "你好"}), ("input.text", {"text": "здравствуйте"}),
    key("Enter"),
    mouse("click", TARGET_AT), mouse("click", TARGET_AT, count=2),
    ("input.wheel", {"event": {**TARGET_AT, "delta_y": 100, "delta_mode": "pixel"}}),
    ("input.wheel", {"event": {**TARGET_AT, "delta_y": 100, "delta_mode": "pixel"}}),
    mouse("down", TARGET_AT, "right"), mouse("up", TARGET_AT, "right"),
    key("Escape"),
    mouse("click", TARGET_AT, "middle"),
]
STEPS_RU = [mouse("click", TEXT_AT), *(key(c) for c in ["KeyG", "KeyH", "KeyB", "KeyD", "KeyT", "KeyN"])]  # привет
STEPS_VALUES = [
    mouse("click", TEXT_AT),
    by_value("down", "Shift", "shift"), by_value("down", "H", "shift"), by_value("up", "H", "shift"),
    by_value("up", "Shift"), by_value("press", "i"), by_value("press", "!"),
    by_value("press", "€"),                                                             # no key of en-US gives it
    by_value("down", "Control", "control"), by_value("press", "a", "control"), by_value("up", "Control"),
    ("input.move_to", TARGET_AT), mouse("click", TARGET_AT, "left", 1, "control"),
]
EXPECTED = {"en-US": "Hi 你好здравствуйте\n", "ru-RU": "привет", "fr-FR": TYPED_FR, "values": "Hi!€",
            "ja-JP": input_methods.TYPED}
# Keys as the page must see them: type, key, code, Shift held.
CAPITAL = [["keydown", "Shift", "ShiftLeft", True], ["keydown", "H", "KeyH", True], ["keypress", "H", "KeyH", True],
           ["keyup", "H", "KeyH", True], ["keyup", "Shift", "ShiftLeft", False]]


def latencies(marks: list[float], events: list[dict]) -> list[float]:
    """For each call: from its sending to the first page handler after it (before the next call)."""
    times = sorted(e["t"] for e in events)
    out = []
    for index, mark in enumerate(marks):
        end = marks[index + 1] if index + 1 < len(marks) else float("inf")
        first = next((t for t in times if mark <= t < end), None)
        if first is not None:
            out.append(first - mark)
    return out


def play(exe: Path, route: Route, layout: str, steps: list) -> dict:
    """One host with a context whose model has `layout`: the page's log after the steps, the send time of each call
    and the engine's windows on the desktop."""
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    model["keyboard"] = model["device"]["keyboard"] = layout
    model["keyboard_keys"] = document(layout)
    pages = Pages({"/": PAGE})
    host = Host(exe, work_folder("lb-input-"), route=route)
    marks: list[float] = []
    try:
        host.start()
        host.open(PROFILE, model, host.profile_dir, [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not pages.wait(1, 30):
            raise SystemExit(f"{layout}: the page did not load")
        time.sleep(1)
        for method, params in steps:
            marks.append(time.time() * 1000)
            host.call(method, {"profile": PROFILE, "page": page, **params}, timeout=10)
            time.sleep(0.15)
        time.sleep(1)
        answer = host.call("script.evaluate", {"profile": PROFILE, "page": page, "expression": "report()",
                                               "world": "main"})
        cursors = [params["cursor"] for name, params in host.received() if name == "page.cursor"]
        pids = {p["ProcessId"] for p in processes(host.host_dir.name)}
        on_screen = [w.__dict__ for w in top_level_windows(pids) if w.on_screen]
    finally:
        host.stop()
        pages.close()
    return {**json.loads(answer["value"]), "marks": marks, "cursors": cursors, "windows_on_screen": on_screen}


def by_value_checks(run: dict) -> dict:
    """What the page saw of the keys given by their characters, of the pointer and of the modifiers."""
    log = run["log"]
    keys = [[e["type"], e["key"], e["code"], e["shift"]] for e in log if e["type"].startswith("key")]
    moves = [[e["x"], e["y"]] for e in log if e["type"] == "mousemove"]
    return {
        "a capital is typed with the Shift key": keys[:len(CAPITAL)] == CAPITAL,
        "a symbol is typed on its key": ["keypress", "!", "Digit1", True] in keys,
        "Control and A select all": run["selected"] == [0, len(EXPECTED["values"])],
        "the pointer moved": [TARGET_AT["x"], TARGET_AT["y"]] in moves,
        "the cursor of the page": run["cursors"] == ["text", "pointer"],
        "a click with Control held": any(e["type"] == "click" and e["ctrl"] for e in log),
    }


def verdict(runs: dict[str, dict]) -> dict:
    en = runs["en-US"]["log"]
    on_target = [e for e in en if e.get("target") in ("d", "z")]
    checks = {f"text typed in {layout}": runs[layout]["value"] == text for layout, text in EXPECTED.items()}
    checks.update({
        # Chrome's own `compositionend` is untrusted, as genuine Chrome 159 shows.
        "every event trusted": all(e["trusted"] or e["type"] == "compositionend"
                                   for run in runs.values() for e in run["log"]),
        "click reached the target": any(e["type"] == "click" and e["detail"] == 1 for e in on_target),
        "double click": any(e["type"] == "dblclick" for e in on_target),
        "right button": any(e["type"] == "contextmenu" for e in on_target),
        # Over a scrollable box Chrome on Windows starts autoscroll on a middle click (no auxclick), as it does for
        # a person: the press itself must reach the page.
        "middle button": any(e["type"] == "mousedown" and e["button"] == 1 for e in on_target),
        "wheel scrolled": runs["en-US"]["scrollTop"] > 0,
        "no window on the desktop": not any(run["windows_on_screen"] for run in runs.values()),
        **by_value_checks(runs["values"]),
        **french_checks(runs["fr-FR"]),
        **input_methods.checks(runs["ja-JP"]),
    })
    return checks


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    route = Route()
    try:
        runs = {"en-US": play(args.exe, route, "en-US", STEPS_EN), "ru-RU": play(args.exe, route, "ru-RU", STEPS_RU),
                "fr-FR": play(args.exe, route, "fr-FR", [mouse("click", TEXT_AT), *STEPS_FR]),
                "ja-JP": play(args.exe, route, "ja-JP", [mouse("click", TEXT_AT), *input_methods.STEPS]),
                "values": play(args.exe, route, "en-US", STEPS_VALUES)}
        early, kinds = input_early.play(args.exe, route, MODEL), input_pages.play(args.exe, route, MODEL)
    finally:
        route.close()
    gaps = sorted(g for run in runs.values() for g in latencies(run["marks"], run["log"]))
    checks = verdict(runs) | early["checks"] | kinds["checks"]
    summary = {layout: {"value": run["value"], "events": len(run["log"])} for layout, run in runs.items()}
    summary.update({"scrollTop": runs["en-US"]["scrollTop"], "early": early, "kinds": kinds["pages"], "checks": checks,
                    "latency_ms": {"p50": round(gaps[len(gaps) // 2], 1), "p95": round(gaps[int(len(gaps) * 0.95)], 1),
                                   "max": round(gaps[-1], 1)} if gaps else None})
    (args.out / "events.json").write_text(json.dumps({k: v["log"] for k, v in runs.items()}, indent=1,
                                                     ensure_ascii=False), encoding="utf-8")
    (args.out / "summary.json").write_text(json.dumps(summary, indent=1, ensure_ascii=False), encoding="utf-8")
    # The runner's console is not UTF-8: the typed Russian and Chinese text is escaped there (the files keep it).
    print(json.dumps(summary, indent=1))
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
