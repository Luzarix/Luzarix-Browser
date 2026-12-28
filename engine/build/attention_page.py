"""The page of `attention_check.py`: it writes down what a page can learn of its window's place on the desktop, with the
state every event finds, how often it is drawn and how exact its timers are."""

from __future__ import annotations

PAGE = b"""<!doctype html><meta charset="utf-8"><title>attention</title>
<style>body{margin:0;font:16px Arial}#text{position:absolute;left:20px;top:20px;width:200px;height:30px}
#list{position:absolute;left:20px;top:140px;width:200px;height:30px}
#wide{position:absolute;left:20px;top:200px;width:200px;height:30px}</style>
<input id="text" autocomplete="off"><p id="count" style="margin-top:80px"></p>
<select id="list"><option>One<option>Two<option>Three</select>
<button id="wide">Whole screen</button>
<script>
let frames = 0, ticks = 0, count = 0, moved = false, last = "";
const state = () => ({focus: document.hasFocus(), shown: document.visibilityState, at: [screenX, screenY],
  size: [outerWidth, outerHeight, innerWidth, innerHeight]});
const note = (type, extra) => fetch("/report", {method: "POST",
  body: JSON.stringify({n: ++count, time: Date.now(), type, ...state(), ...extra})});
const draw = () => { document.getElementById("count").textContent = ++frames; requestAnimationFrame(draw); };
draw();
document.getElementById("wide").onclick = () =>
  document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen();
const tick = () => { ++ticks; setTimeout(tick, 4); };
tick();
for (const type of ["focus", "blur"]) addEventListener(type, (e) => e.target === window && note(type));
for (const type of ["pointerdown", "mousedown", "click", "keydown"])
  addEventListener(type, (e) => { moved = false; note(type, {trusted: e.isTrusted}); }, true);
addEventListener("pointermove", () => { moved || note("pointermove"); moved = true; }, true);
for (const type of ["visibilitychange", "freeze", "resume"]) document.addEventListener(type, () => note(type));
setInterval(() => {
  const now = JSON.stringify(state());
  if (last && now !== last) note("state");
  last = now;
}, 25);
let before = [performance.now(), 0, 0];
setInterval(() => {
  const [then, drawn, ticked] = before, now = performance.now();
  before = [now, frames, ticks];
  note("drawn", {fps: Math.round((frames - drawn) * 1000 / (now - then)),
    tick: Math.round((now - then) * 10 / Math.max(ticks - ticked, 1)) / 10});
}, 500);
note("loaded");
</script>"""

TEXT, LIST, WIDE, EMPTY = (120, 35), (120, 155), (120, 215), (500, 400)
QUIET, KEPT = ("drawn",), ("type", "focus", "shown", "trusted")


# Chrome's clock and this program's differ by some milliseconds; the end of a step is quiet.
CLOCKS = 0.03


def story(reports: list[dict], since: float, until: float) -> list[dict]:
    """What happened between two moments, with the state each event found."""
    since, until = since - CLOCKS, until - CLOCKS
    return [{"ms": round(report["time"] - since * 1000), **{key: report.get(key) for key in KEPT}}
            for report in sorted(reports, key=lambda r: r["n"])
            if report["type"] not in QUIET and since <= report["time"] / 1000 < until]


def line(event: dict) -> str:
    return f"{event['ms']:5d} ms  {event['type']} [{'focus' if event['focus'] else 'no focus'}, {event['shown']}]"


def state_at(reports: list[dict], until: float) -> dict:
    """The page's state at a moment, as its last report before it says."""
    last = max((r for r in reports if r["time"] / 1000 < until), key=lambda r: r["n"])
    drawn = [r for r in reports if r["type"] == "drawn" and r["time"] / 1000 < until]
    pace = {name: drawn[-1][name] if drawn else None for name in ("fps", "tick")}
    return {**{name: last[name] for name in ("focus", "shown", "at", "size")}, **pace}
