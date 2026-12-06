"""Popups of an offscreen window (spike A-01): `<select>`, the date picker, the context menu and a JavaScript alert,
each opened by native input of the engine's development driver (`--luzarix-dev-actions`) on a page served from
memory, and pictured from the browser's own windows (`--luzarix-dev-output`). Nothing reaches the user's screen:
every run also checks that the engine has no shown window on the caller's desktop.

Usage: python engine/build/offscreen_popups.py --out <folder> [--exe <chrome.exe>] [--scenario <name> ...]

The folder receives `<scenario>/<step>-<n>.png` with `<step>.json` (shown windows, their named child windows and
screen bounds), the page's event log, and `popups.json`, the summary.
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session, top_level_windows

# Controls at fixed CSS positions, so the driver's clicks need no layout query. Every event the page sees is posted.
PAGE = b"""<!doctype html><meta charset="utf-8"><title>popups</title>
<style>body{margin:0;font:16px Arial}#s,#d,#dp,#a{position:absolute;left:20px;width:200px;height:30px}
#s{top:20px}#d{top:80px}#dp{top:80px;left:260px;width:120px}#a{top:200px}#t{position:absolute;left:300px;top:260px}</style>
<select id="s"><option>Alpha</option><option>Beta</option><option>Gamma</option><option>Delta</option></select>
<input id="d" type="date" value="2026-12-06"><button id="dp">Pick a date</button>
<button id="a">Alert</button><p id="t">Right-click here for the context menu.</p>
<script>
const post = (o) => fetch("/report", {method: "POST", body: JSON.stringify(o)});
for (const type of ["mousedown", "mouseup", "click", "contextmenu", "change"]) {
  addEventListener(type, (e) => post({type, target: e.target.id, trusted: e.isTrusted, x: e.clientX, y: e.clientY,
                                      button: e.button, detail: e.detail}), true);
}
document.getElementById("dp").onclick = () => document.getElementById("d").showPicker();
document.getElementById("a").onclick = () => alert("Luzarix alert");
post({type: "ready"});
</script>"""

SCENARIOS = {
    "base": [],
    "select": [{"click": [120, 35]}],
    "date": [{"click": [320, 95]}],
    "context": [{"click": [400, 270], "button": "right"}],
    "alert": [{"click": [120, 215]}],
}
SETTLE_MS = 1500
OPEN_MS = 800


def actions(steps: list[dict]) -> list[dict]:
    """Settle, act, wait for the popup, picture everything."""
    return [{"wait_ms": SETTLE_MS}, *steps, {"wait_ms": OPEN_MS}, {"snapshot": "shot"}]


def run(exe: Path, name: str, out: Path) -> dict:
    folder = out / name
    folder.mkdir(parents=True, exist_ok=True)
    for old in folder.iterdir():
        old.unlink()
    steps_file = folder / "actions.json"
    steps_file.write_text(json.dumps(actions(SCENARIOS[name])), encoding="utf-8")
    pages = Pages({"/": PAGE})
    args = ["--luzarix-window=offscreen", "--window-position=120,80", "--window-size=1280,800",
            "--screen-info={0,0 1920x1080 workAreaBottom=48}", f"--luzarix-dev-actions={steps_file}",
            f"--luzarix-dev-output={folder}"]
    session = Session(exe, args)
    try:
        session.start(pages.url("/"))
        deadline = time.monotonic() + 60
        while not (folder / "shot.json").exists() and time.monotonic() < deadline:
            time.sleep(0.2)
        time.sleep(1.0)  # the pictures are written after the index
        on_screen = [w.__dict__ for w in top_level_windows(session.pids()) if w.on_screen]
    finally:
        session.stop()
        pages.close()
    index = json.loads((folder / "shot.json").read_text(encoding="utf-8")) if (folder / "shot.json").exists() else None
    (folder / "events.json").write_text(json.dumps(pages.reports, indent=1), encoding="utf-8")
    pictures = sorted(p.name for p in folder.glob("shot-*.png"))
    windows = [entry for entry in index or [] if "windows" in entry]
    views = [entry for entry in index or [] if "windows" not in entry]
    return {"shown_windows": len(windows) if index is not None else None, "page_views": len(views),
            "pictures": pictures, "index": index,
            "page_events": [e for e in pages.reports if e.get("type") != "ready"], "windows_on_screen": on_screen}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--scenario", action="append", choices=sorted(SCENARIOS))
    args = parser.parse_args(argv)
    summary = {name: run(args.exe, name, args.out) for name in (args.scenario or SCENARIOS)}
    (args.out / "popups.json").write_text(json.dumps(summary, indent=1), encoding="utf-8")
    for name, result in summary.items():
        print(f"{name}: {result['shown_windows']} shown windows, {result['page_views']} page views, "
              f"pictures {result['pictures']}, "
              f"{len(result['page_events'])} page events, on screen {len(result['windows_on_screen'])}")
    return 0 if all(r["shown_windows"] and not r["windows_on_screen"] for r in summary.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
