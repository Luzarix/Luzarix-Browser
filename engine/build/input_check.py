"""Native input of an offscreen page (spike A-03): the engine's development driver types and clicks into a page served
from memory (mouse with click counts, wheel, keys by the profile's layout in en-US and ru-RU, IME composition and
committed text in Russian and Chinese); the page logs every event it sees with the time its handler ran. The check
compares that with the driver's hand-over times (`injected.json`) for the API-to-page latency.

Usage: python engine/build/input_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session, top_level_windows

PAGE = b"""<!doctype html><meta charset="utf-8"><title>input</title>
<style>body{margin:0;font:16px Arial}#t{position:absolute;left:20px;top:20px;width:400px;height:80px}
#z{position:absolute;left:300px;top:200px;width:300px;height:200px;background:#cde;overflow:auto}
#z div{height:1200px}</style><textarea id="t"></textarea><div id="z"><div>target</div></div><script>
const log = [];
const at = () => performance.timeOrigin + performance.now();
const record = (e, extra) => log.push(Object.assign({type: e.type, trusted: e.isTrusted, t: at()}, extra));
for (const type of ["pointerdown", "pointerup", "mousedown", "mouseup", "click", "dblclick", "contextmenu",
                    "auxclick"]) {
  addEventListener(type, (e) => record(e, {detail: e.detail, button: e.button, buttons: e.buttons,
                                           x: e.clientX, y: e.clientY, target: e.target.id}), true);
}
for (const type of ["pointermove", "mousemove", "pointerover", "mouseover", "pointerenter"]) {
  addEventListener(type, (e) => record(e, {x: e.clientX, y: e.clientY}), true);
}
addEventListener("wheel", (e) => record(e, {deltaX: e.deltaX, deltaY: e.deltaY, deltaMode: e.deltaMode}), true);
for (const type of ["keydown", "keypress", "keyup"]) {
  addEventListener(type, (e) => record(e, {code: e.code, key: e.key, keyCode: e.keyCode, shift: e.shiftKey,
                                           repeat: e.repeat}), true);
}
for (const type of ["compositionstart", "compositionupdate", "compositionend"]) {
  addEventListener(type, (e) => record(e, {data: e.data}), true);
}
addEventListener("beforeinput", (e) => record(e, {inputType: e.inputType, data: e.data, composing: e.isComposing}),
                 true);
addEventListener("input", (e) => record(e, {inputType: e.inputType, data: e.data, composing: e.isComposing}), true);
setTimeout(() => fetch("/report", {method: "POST", body: JSON.stringify(
  {log, value: document.getElementById("t").value, scrollTop: document.getElementById("z").scrollTop})}), 9000);
</script>"""

TEXT_AT = [120, 60]
TARGET_AT = [450, 300]


def keys(codes: list[str], layout: str, shift_first: bool = False) -> list[dict]:
    return [{"key": code, "layout": layout, "shift": shift_first and i == 0} for i, code in enumerate(codes)]


STEPS = [
    {"wait_ms": 1500},
    {"click": TEXT_AT},
    *keys(["KeyH", "KeyI", "Space"], "en-US", shift_first=True),               # "Hi "
    *keys(["KeyG", "KeyH", "KeyB", "KeyD", "KeyT", "KeyN", "Space"], "ru-RU"),  # "привет "
    {"compose": "ni"}, {"compose": "nihao"}, {"commit": "你好"},
    {"compose": "zdr"}, {"commit": "здравствуйте"},
    {"key": "Enter", "layout": "en-US"},
    {"click": TARGET_AT, "clicks": 1}, {"click": TARGET_AT, "clicks": 2},
    {"wheel": [0, 120], "at": TARGET_AT}, {"wheel": [0, 120], "at": TARGET_AT},
    {"mouse": "down", "at": TARGET_AT, "button": "right"}, {"mouse": "up", "at": TARGET_AT, "button": "right"},
    {"key": "Escape", "layout": "en-US"},
    {"click": TARGET_AT, "button": "middle"},
]


def latencies(marks: list[dict], events: list[dict]) -> list[float]:
    """For each input step: from its hand-over to the first page handler after it (before the next step)."""
    times = sorted(e["t"] for e in events)
    out = []
    for index, mark in enumerate(marks):
        end = marks[index + 1]["ms"] if index + 1 < len(marks) else float("inf")
        first = next((t for t in times if mark["ms"] <= t < end), None)
        if first is not None:
            out.append(first - mark["ms"])
    return out


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "injected.json").unlink(missing_ok=True)
    steps = args.out / "actions.json"
    steps.write_text(json.dumps(STEPS, ensure_ascii=False), encoding="utf-8")
    pages = Pages({"/": PAGE})
    session = Session(args.exe, ["--luzarix-window=offscreen", "--window-size=1280,800",
                                 "--screen-info={0,0 1920x1080 workAreaBottom=48}", f"--luzarix-dev-actions={steps}",
                                 f"--luzarix-dev-output={args.out}"])
    try:
        session.start(pages.url("/"))
        arrived = pages.wait(1, 40)
        on_screen = [w.__dict__ for w in top_level_windows(session.pids()) if w.on_screen]
    finally:
        session.stop()
        pages.close()
    if not arrived:
        raise SystemExit("no report from the page")
    report = pages.reports[0]
    marks = json.loads((args.out / "injected.json").read_text(encoding="utf-8"))
    gaps = sorted(latencies(marks, report["log"]))
    summary = {"value": report["value"], "scrollTop": report["scrollTop"], "events": len(report["log"]),
               "untrusted": sum(1 for e in report["log"] if not e["trusted"]), "input_steps": len(marks),
               "latency_ms": {"p50": gaps[len(gaps) // 2], "p95": gaps[int(len(gaps) * 0.95)], "max": gaps[-1]}
               if gaps else None, "windows_on_screen": on_screen}
    (args.out / "events.json").write_text(json.dumps(report["log"], indent=1, ensure_ascii=False), encoding="utf-8")
    (args.out / "summary.json").write_text(json.dumps(summary, indent=1, ensure_ascii=False), encoding="utf-8")
    print(json.dumps(summary, indent=1, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
