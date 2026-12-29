"""The pages of `attention_check.py`. The first writes down what a page can learn of its window's place on the desktop, with
the state every event finds and how often it is drawn. The second stands still and tells how exact its timers are: the
frames of a page wake its timers too."""

from __future__ import annotations

NOTE = b"""
let count = 0;
const state = () => ({focus: document.hasFocus(), shown: document.visibilityState, at: [screenX, screenY],
  size: [outerWidth, outerHeight, innerWidth, innerHeight]});
const note = (type, extra) => fetch("/report", {method: "POST",
  body: JSON.stringify({n: Date.now() * 1000 + ++count, time: Date.now(), type, ...state(), ...extra})});
"""

PAGE = b"""<!doctype html><meta charset="utf-8"><title>attention</title>
<style>body{margin:0;font:16px Arial}#text{position:absolute;left:20px;top:20px;width:200px;height:30px}
#list{position:absolute;left:20px;top:140px;width:200px;height:30px}
#wide{position:absolute;left:20px;top:200px;width:200px;height:30px}</style>
<input id="text" autocomplete="off"><p id="count" style="margin-top:80px"></p>
<select id="list"><option>One<option>Two<option>Three</select>
<button id="wide">Whole screen</button>
<script>""" + NOTE + b"""
let frames = 0, moved = false, last = "";
const draw = () => { document.getElementById("count").textContent = ++frames; requestAnimationFrame(draw); };
draw();
document.getElementById("wide").onclick = () =>
  document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen();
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
let before = [performance.now(), 0];
setInterval(() => {
  const [then, drawn] = before, now = performance.now();
  before = [now, frames];
  note("drawn", {fps: Math.round((frames - drawn) * 1000 / (now - then))});
}, 500);
note("loaded");
</script>"""

STILL = b"""<!doctype html><meta charset="utf-8"><title>still</title><p>A page like most: nothing moves.</p>
<script>""" + NOTE + b"""
let ticks = 0, since = performance.now();
const tick = () => { ++ticks; setTimeout(tick, 4); };
tick();
setInterval(() => {
  const now = performance.now();
  note("ticked", {tick: Math.round((now - since) * 10 / ticks) / 10});
  [ticks, since] = [0, now];
}, 1000);
</script>"""

TEXT, LIST, WIDE, EMPTY = (120, 35), (120, 155), (120, 215), (500, 400)
QUIET, KEPT = ("drawn", "ticked"), ("type", "focus", "shown", "trusted")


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
    drawn, ticked = ([r[name] for r in reports if name in r and r["time"] / 1000 < until] for name in ("fps", "tick"))
    # The best of some seconds: a busy computer makes a timer late now and then, a coarse one is never exact.
    pace = {"fps": drawn[-1] if drawn else None, "tick": min(ticked[-4:], default=None)}
    return {**{name: last[name] for name in ("focus", "shown", "at", "size")}, **pace}
