"""Dialogs and permission prompts through `lbc/1` (WU-B4-02): `dialog.opened` and `dialogs.answer` on an offscreen
context of a gateway route.

Pass: a script's `confirm` and `prompt` are told with their texts and take the answer given; a request for a permission
is told once with the site and the permission's name, stays open until it is answered, and the page gets what "Allow"
and "Block" give; a server that asks for a name and a password gets the ones given, or none after "Cancel"; a page
with nothing open refuses an answer.

Usage: python engine/build/prompts_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import json
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host, Route
from tracer_check import MODEL

PROFILE = "00000000-0000-4000-8000-00000000b422"
PAGE = b"""<!doctype html><meta charset="utf-8"><title>prompts</title><p>prompts</p><script>
const answers = {};
const later = (name, make) => setTimeout(async () => { answers[name] = await make(); });
const ask = {
  confirm: () => later("confirm", () => confirm("Sure?")),
  refuse: () => later("refuse", () => confirm("Sure again?")),
  prompt: () => later("prompt", () => prompt("Your name?", "Ann")),
  geolocation: () => navigator.geolocation.getCurrentPosition(() => 0, () => 0),
  midi: () => later("midi", () => navigator.requestMIDIAccess({sysex: true}).then(() => "given", (e) => e.name)),
};
const enter = (name) => later(name, () => fetch("/login").then((response) => response.status));
const state = (name) => navigator.permissions.query({name}).then((status) => status.state);
</script>"""
ASKED = {"confirm": {"accept": True}, "refuse": {"accept": False}, "prompt": {"accept": True, "text": "Eve"},
         "geolocation": {"accept": True}, "midi": {"accept": False}}


LOGIN = ("ann", "se:cret")


class Site(Pages):
    """A site with the page `/login` for one name and password (Basic)."""

    def __init__(self):
        super().__init__({"/": PAGE, "/login": b"in"})
        expected = "Basic " + base64.b64encode(":".join(LOGIN).encode()).decode()
        handler = self.server.RequestHandlerClass
        serve = handler.do_GET

        def do_get(request) -> None:
            if request.path != "/login" or request.headers.get("Authorization") == expected:
                serve(request)
                return
            request.send_response(401)
            request.send_header("WWW-Authenticate", 'Basic realm="Members"')
            request.send_header("Content-Length", "0")
            request.end_headers()

        handler.do_GET = do_get


class Page:
    def __init__(self, host: Host, page: str):
        self.host, self.page = host, page

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, "page": self.page, **params}, timeout=60)

    def value(self, expression: str):
        return self.ask("script.evaluate", expression=expression, world="main")["value"]

    def opened(self, seconds: float) -> dict | None:
        try:
            return self.host.wait_event("dialog.opened", seconds)
        except TimeoutError:
            return None


def log_in(page: Page) -> dict:
    """The login dialog: cancelled, then answered wrongly (asked again), then rightly."""
    seen = {}
    page.value("void enter('cancelled')")
    seen["login"] = told_of(page)
    page.ask("dialogs.answer", accept=False)
    page.value("void enter('entered')")
    seen["login again"] = told_of(page).get("kind")
    page.ask("dialogs.answer", accept=True, username=LOGIN[0], password="wrong")
    seen["login after a wrong one"] = told_of(page).get("kind")
    page.ask("dialogs.answer", accept=True, username=LOGIN[0], password=LOGIN[1])
    return seen


def told_of(page: Page) -> dict:
    return {key: value for key, value in (page.opened(15) or {}).items() if key not in ("profile", "page")}


def play(page: Page) -> dict:
    seen: dict = {}
    for name, answer in ASKED.items():
        page.value(f"void ask.{name}()")
        told = seen[name] = told_of(page)
        if name == "geolocation":
            seen["asked twice"] = page.opened(2)
            seen["before"] = page.value("state('geolocation')")
        if told:
            page.ask("dialogs.answer", **answer)
    seen |= log_in(page)
    time.sleep(1)
    seen["answers"] = page.value("answers")
    seen["after"] = page.value("state('geolocation')")
    try:
        page.ask("dialogs.answer", accept=True)
    except EngineError as error:
        seen["nothing open"] = error.kind
    return seen


def run(exe: Path, route: Route) -> dict:
    site = Site()
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-prompts-")), route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [site.url("/")], restore_session=False)
        page = Page(host, host.wait_event("page.created", 30)["page"]["id"])
        host.wait_event("page.loaded", 30)
        return {"site": site.url(""), **play(page)}
    finally:
        host.stop()
        site.close()


def failures(seen: dict) -> list[str]:
    def permission(name: str) -> bool:
        told = seen[name]
        return (told.get("kind") == "permission" and told.get("permissions") == [name] and bool(told.get("message"))
                and told.get("origin") == seen["site"].rstrip("/"))

    login = seen["login"]
    checks = {
        "a confirm is told": seen["confirm"] == {"kind": "confirm", "message": "Sure?"},
        "a prompt is told": seen["prompt"] == {"kind": "prompt", "message": "Your name?", "default_text": "Ann"},
        "a request for the location is told": permission("geolocation"),
        "a request for MIDI is told": permission("midi"),
        "a login is told": (login.get("kind") == "login" and login.get("origin") == seen["site"].rstrip("/")
                            and bool(login.get("message"))),
        "a login is told each time": seen["login again"] == seen["login after a wrong one"] == "login",
        "a request is told once": seen["asked twice"] is None,
        "it stays open until the answer": seen["before"] == "prompt",
        "the page gets the answers": seen["answers"] == {"confirm": True, "refuse": False, "prompt": "Eve",
                                                         "midi": "NotAllowedError", "cancelled": 401, "entered": 200},
        "the location is allowed": seen["after"] == "granted",
        "nothing open": seen.get("nothing open") == "not_found",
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
        seen = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen)
    (args.out / "prompts.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
