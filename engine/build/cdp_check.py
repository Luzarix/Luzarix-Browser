"""DevTools clients over `lbc/1` (WU-B7-07): `cdp.open`, `cdp.send`, `cdp.close` on an offscreen context.

Pass: a client gets answers and events, long messages arrive whole both ways; tabs and contexts it opens belong to the
profile and carry its device model; the page of a client that listens to the console sees nothing of it: the traps
planted on logged errors, lists and objects say what they say in a Chrome nobody listens to;
`navigator.webdriver` stays false; a closed connection is gone.

Usage: python engine/build/cdp_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import itertools
import json
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import common
from context_check import PROFILE, Context
from lbc_host import Host, Route
from tracer_check import MODEL

PART = 512 * 1024
LONG = 3_000_000
TAB_SECONDS = 20
# What tells a page that somebody describes what it logs. Each trap is sprung in some Chrome with DevTools connected;
# the console itself reads three of them, so they are sprung in genuine Chrome 159 without a listener too.
UNHEARD = {"silent": False, "read": "own", "formatted": 2,
           "sprung": ["a getter of a class", "a proxy (get)", "the columns of a table"]}
PAGE = b"""<!doctype html><meta charset="utf-8"><title>traps</title><p>text</p><script>
function traps() {
  const sprung = new Set(), hit = (name) => () => { sprung.add(name); return "sprung"; };
  const getterOf = (object, name) => Object.getOwnPropertyDescriptor(object, name).get;
  const own = Error.prepareStackTrace;
  let formatted = 0;
  Error.prepareStackTrace = () => { formatted += 1; return "own"; };
  const first = new Error("first"), moved = new Error("moved");
  if (getterOf(moved, "stack")) Object.defineProperty(moved, "message", {get: getterOf(moved, "stack")});
  console.debug(first, {first}, [first], moved);
  const silent = formatted === 0;
  const read = first.stack;
  Error.prepareStackTrace = own;
  class Named extends Error { get name() { return hit("a getter of a class")(); } }
  console.debug(new Named("named"));
  console.debug(Object.defineProperty(new Error("own"), "stack", {get: hit("a getter of an error")}));
  const handler = Object.fromEntries(["get", "has", "ownKeys", "getOwnPropertyDescriptor", "getPrototypeOf"]
    .map((name) => [name, () => { sprung.add(`a proxy (${name})`); return name === "ownKeys" ? [] : undefined; }]));
  console.debug(Object.setPrototypeOf(new Error("proxy"), new Proxy({}, handler)), Object.create(new Proxy({}, handler)));
  console.debug(Object.defineProperty(document.querySelectorAll("p"), "length", {get: hit("the length of a list")}));
  const flags = Object.defineProperty({}, "all", {enumerable: true, get: getterOf(RegExp.prototype, "flags")});
  console.debug(Object.defineProperty(flags, "global", {get: hit("a getter read by a built-in one")}));
  console.table([{a: 1}], Object.defineProperty([], 0, {get: hit("the columns of a table")}));
  return {silent, read, formatted, sprung: [...sprung]};
}
const signs = () => ({webdriver: navigator.webdriver, cores: navigator.hardwareConcurrency, agent: navigator.userAgent,
  names: Object.keys(self).filter((name) => /cdc_|cdp|driver|playwright|puppeteer/i.test(name))});
</script>"""


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(PAGE)))
        self.end_headers()
        self.wfile.write(PAGE)

    def log_message(self, *args):
        pass


class Client:
    """A DevTools client of the context, as the service passes it on."""

    def __init__(self, ctx: Context, name: str):
        self.ctx, self.name, self.ids = ctx, name, itertools.count(1)
        ctx.ask("cdp.open", connection=name)

    def events(self, method: str) -> list[dict]:
        told = [json.loads(event["message"]) for name, event in self.ctx.told
                if name == "cdp.message" and event["connection"] == self.name]
        return [message["params"] for message in told if message.get("method") == method]

    def command(self, method: str, session: str | None = None, **params) -> dict:
        number = next(self.ids)
        message = json.dumps({"id": number, "method": method, "params": params,
                              **({"sessionId": session} if session else {})})
        for at in range(0, len(message), PART):
            self.ctx.ask("cdp.send", connection=self.name, message=message[at:at + PART],
                         more=at + PART < len(message))
        answer = self.ctx.wait("cdp.message", lambda event: event["connection"] == self.name
                               and json.loads(event["message"]).get("id") == number, 30)
        return json.loads(answer["message"]) if answer else {}

    def attach(self, target: str) -> str:
        return self.command("Target.attachToTarget", targetId=target, flatten=True)["result"]["sessionId"]

    def value(self, session: str, expression: str):
        answer = self.command("Runtime.evaluate", session, expression=expression, returnByValue=True)
        return answer.get("result", {}).get("result", {}).get("value")

    def open_tab(self, site: str, **where) -> dict:
        """The signs of a tab this client opens."""
        target = self.command("Target.createTarget", url=f"{site}/tab", **where)
        if "result" not in target:
            return target
        session = self.attach(target["result"]["targetId"])
        # A tab starts with an empty document of its own, in every Chrome.
        ready = "location.pathname === '/tab' && document.readyState === 'complete' ? signs() : null"
        end = time.monotonic() + TAB_SECONDS
        while (signs := self.value(session, ready)) is None and time.monotonic() < end:
            time.sleep(0.1)
        return signs


def play(ctx: Context, site: str) -> dict:
    ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    seen: dict = {"alone": ctx.value("traps()"), "signs": ctx.value("signs()")}
    client = Client(ctx, "one")
    seen["version"] = client.command("Browser.getVersion").get("result", {})
    targets = client.command("Target.getTargets")["result"]["targetInfos"]
    page = next(target for target in targets if target["url"] == f"{site}/")
    session = client.attach(page["targetId"])
    client.command("Runtime.enable", session)
    seen["listened"] = client.value(session, "traps()")
    seen["signs listened"] = client.value(session, "signs()")
    seen["logged"] = [argument.get("description", "") for call in client.events("Runtime.consoleAPICalled")
                      for argument in call["args"]]
    seen["long"] = client.value(session, f"'{'x' * LONG}'.length")
    seen["long answer"] = len(client.value(session, f"'y'.repeat({LONG})") or "")
    seen["tab"] = client.open_tab(site)
    created = ctx.wait("page.created", lambda event: event["page"]["url"].endswith("/tab"), 10)
    seen["tab is told"] = created is not None or any(p["url"].endswith("/tab")
                                                     for p in ctx.ask("pages.list")["pages"])
    context = client.command("Target.createBrowserContext").get("result", {}).get("browserContextId")
    seen["own context"] = client.open_tab(site, browserContextId=context) if context else None
    seen["open twice"] = ctx.refused("cdp.open", connection="one")
    ctx.ask("cdp.close", connection="one")
    seen["closed"] = ctx.refused("cdp.send", connection="one", message="{}")
    return seen


def failures(seen: dict) -> list[str]:
    own = {**seen["signs"], "webdriver": False, "names": []}
    logged = seen["logged"]
    checks = {
        "the traps say what they say in Chrome": seen["alone"] == UNHEARD,
        "a client gets answers": seen["version"].get("protocolVersion") == "1.3",
        "the page sees no client that listens": seen["listened"] == UNHEARD,
        "the page has no sign of automation": seen["signs"] == own and seen["signs listened"] == own,
        "the client reads what is logged": any(text.startswith("Error: first\n    at ") for text in logged),
        "long commands arrive whole": seen["long"] == LONG,
        "long answers arrive whole": seen["long answer"] == LONG,
        "a new tab is the profile's": seen["tab"] == own and seen["tab is told"],
        "a new context has the device model": seen["own context"] == own,
        "a connection opens once": seen["open twice"] == "invalid_state",
        "a closed connection is gone": seen["closed"] == "not_found",
    }
    return [name for name, passed in checks.items() if not passed]


def run(exe: Path, route: Route) -> dict:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-cdp-")), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        return play(Context(host, host.wait_event("page.created", 30)["page"]["id"]),
                    f"http://127.0.0.1:{server.server_port}")
    finally:
        host.stop()
        server.shutdown()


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
    (args.out / "cdp.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    print(*(f"FAIL {problem}" for problem in problems), f"{len(problems)} failures", sep="\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
