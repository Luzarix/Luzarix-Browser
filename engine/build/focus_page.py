"""The page of `focus_check.py` and what it says about the focus: every event with the state it finds, and every change
of the state that comes without one."""

from __future__ import annotations

PAGE = b"""<!doctype html><meta charset="utf-8"><title>focus</title>
<style>body{margin:0;font:16px Arial}form,select,button,input{position:absolute;margin:0;box-sizing:border-box}
form{left:0;top:0}#text{left:20px;top:20px}#field{left:800px;top:20px}#list{left:20px;top:80px}#date{left:20px;top:140px}
#pick{left:260px;top:140px}#place{left:20px;top:200px}#alert{left:20px;top:260px}#added{left:20px;top:320px}#small{left:20px;top:380px}
#text,#field,#list,#date,#pick,#place,#alert,#added,#small{width:200px;height:30px}</style>
<input id="text" autocomplete="off"><form action="/"><input id="field" name="nickname"></form>
<select id="list"><option>Alpha</option><option>Beta</option><option>Gamma</option></select>
<input id="date" type="date" value="2026-12-06"><button id="pick">Pick</button>
<button id="place">Place</button><button id="alert">Alert</button><button id="added">Extension</button>
<button id="small">Window</button>
<script>
let count = 0, last = "";
const name = (o) => o === window ? "window" : o === document ? "document" : o?.id || o?.localName || null;
const state = () => ({focus: document.hasFocus(), active: name(document.activeElement),
  ring: name(document.querySelector(":focus-visible")), shown: document.visibilityState});
const note = (type, target) => {
  const now = state();
  last = JSON.stringify(now);
  fetch("/report", {method: "POST", body: JSON.stringify({n: ++count, at: Date.now(), type, target, ...now})});
};
addEventListener("keydown", (e) => note("key " + (e.ctrlKey ? "Control+" : "") + e.code, name(e.target)), true);
for (const type of ["focus", "blur", "mousedown", "contextmenu", "click", "change"])
  addEventListener(type, (e) => note(type, name(e.target)), true);
document.addEventListener("visibilitychange", () => note("visibilitychange", "document"));
setInterval(() => JSON.stringify(state()) === last || note("state", null), 25);
const on = (id, act) => document.getElementById(id).onclick = act;
on("pick", () => document.getElementById("date").showPicker());
on("place", () => navigator.geolocation.getCurrentPosition(() => note("place", null), () => note("no place", null)));
on("alert", () => { note("alert opens", null); alert("Hello"); note("alert closed", null); });
on("added", () => { location.hash = "open"; });
on("small", () => {
  const small = open("/small", "small", "width=300,height=200");
  setTimeout(() => small.close(), 2000);
});
addEventListener("hashchange", () => note("said", location.hash.slice(1)));
note("loaded", [outerHeight - innerHeight, screenX, screenY].join());
</script>"""

# Points of the page (CSS pixels).
TEXT, FIELD, LIST, PICK = (120, 35), (900, 35), (120, 95), (360, 155)
PLACE, ALERT, ADDED, WINDOW = (120, 215), (120, 275), (120, 335), (120, 395)
EMPTY, BESIDE = (700, 400), (300, 650)
STATE = ("focus", "active", "ring", "shown")


def newest(reports: list[dict]) -> dict:
    """The last report of the document that is open now: each document counts its own."""
    first = max(at for at, report in enumerate(reports) if report["type"] == "loaded" or at == 0)
    return max(reports[first:], key=lambda report: report["n"])


def story(reports: list[dict]) -> list[str]:
    """What happened, one line for each event: `blur window`, with the state when it differs from the one before."""
    lines, before = [], None
    for report in sorted(reports, key=lambda r: r["n"]):
        if report["type"] == "said":  # the extension's words, not the browser's doing
            continue
        state = {key: report[key] for key in STATE}
        changed = [f"{key}={state[key]}" for key in STATE if before is not None and state[key] != before[key]]
        what = " ".join(str(part) for part in (report["type"], report["target"]) if part)
        lines.append(f"{what} [{', '.join(changed)}]" if changed else what)
        before = state
    return lines


def state_of(report: dict) -> dict:
    return {key: report[key] for key in STATE}
