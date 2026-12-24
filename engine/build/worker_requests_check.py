"""Requests of workers in `network.log.subscribe` and under `network.rules.set` (WU-B5-05), on an offscreen context of a
gateway route.

Pass: every request of a page's dedicated worker, of a shared worker and of a service worker is told once with the
worker's kind and script, the loading of that script too, and a dedicated worker's with its page; a worker started
before the log is on is in it; a page's own request names no worker; after the log is off nothing is told; blocked
addresses fail for every worker and its web sockets, set headers reach the server, also from a service worker that ran
before the first rules.

Usage: python engine/build/worker_requests_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import common
from context_check import PROFILE, Context
from lbc_host import Host, Route
from tracer_check import MODEL

KINDS = ("dedicated", "shared", "service")
# Every worker answers {ask: path} with what `fetch` got, {socket: path} when the socket is closed.
WORK = """
const work = async ({ask, socket}) => {
  if (socket) {
    return new Promise((done) => { const s = new WebSocket(`ws://${location.host}${socket}`); s.onclose = () => done("closed"); });
  }
  return fetch(ask, {cache: "no-store"}).then((r) => r.json(), () => "failed");
};
"""
SCRIPTS = {
    "/dedicated.js": WORK + "onmessage = async (e) => postMessage(await work(e.data));",
    "/shared.js": WORK + "onconnect = (c) => { const port = c.ports[0];"
                         " port.onmessage = async (e) => port.postMessage(await work(e.data)); };",
    "/service.js": WORK + "oninstall = () => skipWaiting(); onactivate = (e) => e.waitUntil(clients.claim());"
                          " onmessage = (e) => e.waitUntil(work(e.data).then((v) => e.ports[0].postMessage(v)));",
}
PAGE = """<!doctype html><meta charset="utf-8"><title>workers</title><script>
const answer = (port, send) => new Promise((done) => { port.onmessage = (e) => done(e.data); send(); });
const ways = {
  dedicated: () => { const w = window.d ??= new Worker("/dedicated.js"); return (m) => answer(w, () => w.postMessage(m)); },
  shared: () => { const w = window.s ??= new SharedWorker("/shared.js"); w.port.start();
    return (m) => answer(w.port, () => w.port.postMessage(m)); },
  service: async () => { await navigator.serviceWorker.register("/service.js", {scope: "/of-service/"});
    const it = (await navigator.serviceWorker.getRegistrations())[0];
    while (!it.active) await new Promise((r) => setTimeout(r, 50));
    return (m) => { const c = new MessageChannel(); return answer(c.port1, () => it.active.postMessage(m, [c.port2])); }; }};
const tell = async (kind, message) => (await ways[kind]())(message);
</script>"""
RULES = [{"url_pattern": "*/blocked*", "action": "block"},
         {"url_pattern": "*/changed*", "action": {"set_headers": {"X-Rule": "one"}}}]


class Handler(BaseHTTPRequestHandler):
    sockets: list[tuple[str, str | None]] = []

    def do_GET(self):
        path = self.path.split("?")[0]
        kind, body = "application/json", json.dumps({"rule": self.headers.get("X-Rule")})
        if path == "/":
            kind, body = "text/html; charset=utf-8", PAGE
        elif path in SCRIPTS:
            kind, body = "text/javascript", SCRIPTS[path]
        elif self.headers.get("Upgrade"):
            self.sockets.append((path, self.headers.get("X-Rule")))
        data = body.encode("utf-8")
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


def tell(ctx: Context, kind: str, **message):
    return ctx.value(f"tell({json.dumps(kind)}, {json.dumps(message)})")


def told(ctx: Context, marks: list[str]) -> dict[str, list[dict]]:
    """The events about an address with each mark. A worker tells of its requests on a way of its own, after the page
    has its answer, and what is under way when the log goes off is lost: so every mark is waited for, then a moment
    more for an event told twice."""
    for mark in marks:
        ctx.wait("network.request", lambda event, part=mark: part in event["url"])
    ctx.wait("network.request", lambda event: False, 1)
    return {mark: found(ctx, mark) for mark in marks}


def found(ctx: Context, mark: str) -> list[dict]:
    return [event for name, event in ctx.told if name == "network.request" and mark in event["url"]]


def logged(ctx: Context, site: str) -> dict:
    """The log of a page that starts every worker, of a second request of each, and of the page's own one."""
    ctx.ask("network.log.subscribe", enabled=True)
    ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    seen: dict = {"asked": {kind: tell(ctx, kind, ask=f"/data.json?{kind}") for kind in KINDS}}
    ctx.value("fetch('/data.json?page').then((r) => r.text())")
    seen["events"] = told(ctx, [*(f"?{kind}" for kind in KINDS), "?page", *SCRIPTS])
    ctx.ask("network.log.subscribe", enabled=False)
    seen["silent"] = [tell(ctx, kind, ask="/data.json?silent") for kind in KINDS]
    ctx.ask("network.log.subscribe", enabled=True)
    seen["again"] = [tell(ctx, kind, ask=f"/data.json?again-{kind}") for kind in KINDS]
    seen["events"] |= told(ctx, [f"?again-{kind}" for kind in KINDS])
    # Again at the end: a request of the first part told a second time later is a fault too.
    seen["events"] = {mark: found(ctx, mark) for mark in [*seen["events"], "?silent"]}
    return seen


def ruled(ctx: Context, site: str) -> dict:
    """What the workers get under the rules: the page is loaded again, the service worker has been running."""
    seen: dict = {"count": ctx.ask("network.rules.set", rules=RULES)["count"]}
    ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    seen["got"] = {kind: {name: tell(ctx, kind, ask=f"/{name}.json") for name in ("blocked", "changed", "plain")}
                   for kind in KINDS}
    Handler.sockets.clear()
    for kind in KINDS:
        tell(ctx, kind, socket=f"/blocked-{kind}")
        tell(ctx, kind, socket=f"/changed-{kind}")
    seen["sockets"] = sorted(Handler.sockets)
    return seen


def failures(seen: dict, site: str) -> list[str]:
    events, got = seen["log"]["events"], seen["rules"]["got"]

    def by(kind: str, found: list[dict]) -> bool:
        """One event, of the worker, with the page only for the page's own worker."""
        worker = {"kind": kind, "url": f"{site}/{kind}.js"}
        return len(found) == 1 and found[0].get("worker") == worker and ("page" in found[0]) == (kind == "dedicated")

    page = events["?page"]
    checks = {
        **{f"a request of a {kind} worker is told once, as its": by(kind, events[f"?{kind}"]) for kind in KINDS},
        **{f"the script of a {kind} worker is told as its": by(kind, events[f"/{kind}.js"]) for kind in KINDS},
        **{f"a {kind} worker that already runs is in the log": by(kind, events[f"?again-{kind}"]) for kind in KINDS},
        "a page's request names no worker": len(page) == 1 and "worker" not in page[0] and "page" in page[0],
        "nothing is told while the log is off": not events["?silent"],
        "workers get their answers with the log on": seen["log"]["asked"] == {kind: {"rule": None} for kind in KINDS},
        "the rules are counted": seen["rules"]["count"] == len(RULES),
        **{f"a {kind} worker keeps to the rules":
           got[kind] == {"blocked": "failed", "changed": {"rule": "one"}, "plain": {"rule": None}} for kind in KINDS},
        "web sockets of workers keep to the rules":
            seen["rules"]["sockets"] == sorted([f"/changed-{kind}", "one"] for kind in KINDS),
    }
    return [name for name, passed in checks.items() if not passed]


def run(exe: Path, route: Route) -> tuple[dict, str]:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-workers-")), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        ctx = Context(host, host.wait_event("page.created", 30)["page"]["id"])
        seen = {"log": logged(ctx, site), "rules": ruled(ctx, site)}
        return json.loads(json.dumps(seen)), site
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
        seen, site = run(args.exe or common.dev_exe(), route)
    finally:
        route.close()
    problems = failures(seen, site)
    (args.out / "workers.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    print(*(f"FAIL {problem}" for problem in problems), f"{len(problems)} failures", sep="\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
