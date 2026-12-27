"""`script.evaluate` of `lbc/1` on a page that is careful: its policy forbids `eval`, it watches its own functions, its
errors and the violations of its policy, on an offscreen context of a gateway route.

Pass: in both worlds a script gives its value, the value of its promise or what it threw; it may use the names of an
earlier script again; it answers when it has run, also when it left a dialog behind that opens right after it; a promise
that never settles ends with the time given, one of a page that is left ends with the page. The page notices nothing of a
script in the isolated world, and nothing of one in its own world either that the script does not do itself: no `eval`,
no violation, no error event, no other name in its window.

Usage: python engine/build/script_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route
from tracer_check import MODEL
from work_folder import work_folder

PROFILE = "00000000-0000-4000-8000-00000000b423"
POLICY = {"Content-Security-Policy": "default-src 'self'; script-src 'self'; report-uri /violation"}
WATCH = b"""const noticed = [];
const names = () => Object.getOwnPropertyNames(window).sort().join();
const atFirst = names();
for (const type of ["error", "unhandledrejection"]) addEventListener(type, () => noticed.push(type));
document.addEventListener("securitypolicyviolation", (event) => noticed.push(`violation ${event.violatedDirective}`));
const watched = (owner, name) => {
  const real = owner[name];
  owner[name] = function (...args) { noticed.push(name); return Reflect.apply(real, this, args); };
};
watched(window, "eval");
watched(window, "Function");
watched(Object, "create");
Error.prepareStackTrace = (error) => { noticed.push("prepareStackTrace"); return String(error); };
"""
SITE = {"/": b'<!doctype html><meta charset="utf-8"><title>careful</title><p>careful</p><script src="/watch.js"></script>',
        "/watch.js": WATCH, "/next": b"<!doctype html><title>next</title>"}
WORLDS = ("isolated", "main")
# expression -> [value, type, the beginning of what it threw]
SCRIPTS: dict[str, list] = {
    "6 * 7": [42, "number", None],
    "const twice = 21; twice * 2": [42, "number", None],
    "const twice = 4; twice // a word at the end": [4, "number", None],
    "let sum = 0; for (const each of [1, 2, 3]) sum += each; sum": [6, "number", None],
    "document.title": ["careful", "string", None],
    "undefined": [None, "undefined", None],
    "null": [None, "object", None],
    "() => 1": [None, "function", None],
    "({a: [1, {b: 'c'}], d: null})": [{"a": [1, {"b": "c"}], "d": None}, "object", None],
    "Promise.resolve('kept')": ["kept", "string", None],
    "(async () => { await new Promise((go) => setTimeout(go, 50)); return 'later'; })()": ["later", "string", None],
    "({then: (go) => go('like a promise')})": ["like a promise", "string", None],
    "throw new RangeError('too far')": [None, "undefined", "RangeError: too far"],
    "throw 'a word'": [None, "undefined", "a word"],
    "Promise.reject(new TypeError('no'))": [None, "undefined", "TypeError: no"],
    "nowhere.to": [None, "undefined", "ReferenceError: nowhere is not defined"],
    "1 +": [None, "undefined", "SyntaxError"],
}
QUICK_SECONDS = 5


class Page:
    def __init__(self, host: Host, site: Pages, page: str):
        self.host, self.site, self.page = host, site, page

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.page, **params}, timeout=60)

    def run(self, expression: str, world: str, **params) -> list:
        answer = self.ask("script.evaluate", expression=expression, world=world, **params)
        threw = answer.get("exception")
        return [answer["value"], answer["type"], threw and threw.splitlines()[0]]

    def timed(self, expression: str, world: str, **params) -> tuple[list, bool]:
        started = time.monotonic()
        return self.run(expression, world, **params), time.monotonic() - started < QUICK_SECONDS

    def answer_dialog(self) -> bool:
        """False when none opens."""
        try:
            self.host.wait_event("dialog.opened", 5)
        except TimeoutError:
            return False
        self.ask("dialogs.answer", accept=True)
        return True

    def noticed(self) -> dict:
        """What the page has written down since it was opened; read by a plain script of its own world."""
        return {"by itself": self.run("noticed.splice(0)", "main")[0],
                "names": self.run("names() === atFirst", "main")[0],
                "reported": len(self.site.reports)}


def values(page: Page, world: str) -> dict:
    """The scripts whose answer is not the expected one."""
    wrong = {}
    for expression, expected in SCRIPTS.items():
        value, kind, threw = page.run(expression, world)
        fits = threw is None if expected[2] is None else (threw or "").startswith(expected[2])
        if [value, kind] != expected[:2] or not fits:
            wrong[expression] = [value, kind, threw]
    return wrong


def endings(page: Page, world: str) -> dict:
    """The scripts that leave something behind: a dialog, a promise nobody keeps, a page that is left."""
    seen: dict = {}
    answer, quick = page.timed("void setTimeout(() => alert('Hello'), 0)", world, timeout_ms=9000)
    seen["with a dialog"] = [answer[2], quick, page.answer_dialog()]
    seen["never kept"] = page.run("globalThis.kept = new Promise(() => 0)", world, timeout_ms=1000)[2]
    page.run("void delete globalThis.kept", world)
    left, quick = page.timed("setTimeout(() => { location.href = '/next'; }, 100); new Promise(() => 0)", world,
                             timeout_ms=20000)
    seen["of a page that is left"] = [left[2], quick]
    page.ask("pages.navigate", url=page.site.url("/"))
    return seen


def play(page: Page) -> dict:
    seen: dict = {}
    for world in WORLDS:
        page.ask("pages.navigate", url=page.site.url("/"))
        started = time.monotonic()
        wrong = values(page, world)
        seen[world] = {"wrong": wrong, "noticed": page.noticed(),
                       "seconds": round(time.monotonic() - started, 2), "endings": endings(page, world)}
    return seen


def run(exe: Path, route: Route) -> dict:
    site = Pages(SITE, {"/": POLICY})
    host = Host(exe, work_folder("lb-script-"), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.profile_dir, [site.url("/")], restore_session=False)
        page = Page(host, site, host.wait_event("page.created", 30)["page"]["id"])
        host.wait_event("page.loaded", 30)
        return play(page)
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    """What is not as it must be, in words; empty when the check passes."""
    out = []
    for world in WORLDS:
        part = seen[world]
        out += [f"{world}: {expression} gave {got}" for expression, got in part["wrong"].items()]
        if part["noticed"] != {"by itself": [], "names": True, "reported": 0}:
            out.append(f"{world}: the page noticed {part['noticed']}")
        ends = part["endings"]
        if ends["with a dialog"] != [None, True, True]:
            out.append(f"{world}: a script that leaves a dialog behind answered {ends['with a dialog']}")
        if "timed out" not in (ends["never kept"] or ""):
            out.append(f"{world}: a promise nobody keeps ended with {ends['never kept']}")
        if not (ends["of a page that is left"][0] and ends["of a page that is left"][1]):
            out.append(f"{world}: the script of a page that is left ended with {ends['of a page that is left']}")
    return out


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
    (args.out / "script.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
