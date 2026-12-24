"""`network.rules.set` (WU-B5-05): requests blocked and request headers changed, on an offscreen context of a gateway
route.

Pass: a blocked address fails for the page and is logged so, a set header reaches the server, an emptied one does not;
an address no rule is about goes out as before; a frame, a web socket and a navigation keep to the rules too; a rule
HTTP does not allow is refused; without rules everything is as at first.

Usage: python engine/build/rules_check.py --out <folder> [--exe <chrome.exe>]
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

PAGE = b"""<!doctype html><meta charset="utf-8"><title>rules</title><script>
const ask = (path) => fetch(path, {cache: "no-store"}).then((r) => r.json(), () => "failed");
const socket = (path) => new Promise((done) => { const s = new WebSocket(`ws://${location.host}${path}`);
  s.onclose = () => done("closed"); });
</script>"""
RULES = [{"url_pattern": "*/blocked*", "action": "block"},
         {"url_pattern": "*/changed*", "action": {"set_headers": {"X-Rule": "one", "Accept-Language": ""}}}]
WRONG = {"no pattern": {"url_pattern": "", "action": "block"},
         "no header": {"url_pattern": "*", "action": {"set_headers": {"bad name": "1"}}},
         "a line break": {"url_pattern": "*", "action": {"set_headers": {"X-Rule": "1\r\nX: 2"}}}}


class Handler(BaseHTTPRequestHandler):
    asked: list[dict] = []

    def do_GET(self):
        path = self.path.split("?")[0]
        self.asked.append({"path": path, "rule": self.headers.get("X-Rule")})
        page = path == "/"
        body = PAGE if page else json.dumps({k.lower(): v for k, v in self.headers.items()}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "text/html" if page else "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


def requests(ctx: Context, site: str) -> dict:
    """What a freshly loaded page gets from an address of each rule and from one of none."""
    ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    return {name: ctx.value(f"ask('/{name}.json')") for name in ("blocked", "changed", "plain")}


def play(ctx: Context, site: str) -> dict:
    seen: dict = {"before": requests(ctx, site), "count": ctx.ask("network.rules.set", rules=RULES)["count"]}
    ctx.ask("network.log.subscribe", enabled=True)
    seen["ruled"] = requests(ctx, site)
    seen["logged"] = ctx.wait("network.request", lambda event: "/blocked" in event["url"], 20)
    ctx.value("Promise.all([socket('/blocked-socket'), socket('/changed-socket')])")
    # By name: the browser asks for the site's icon whenever it gets to it.
    seen["sockets"] = [asked for asked in Handler.asked if asked["path"].endswith("-socket")]
    page = ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/changed-page", wait="load")
    seen["page"] = json.loads(ctx.value("document.querySelector('pre').textContent")).get("x-rule") if page else None
    seen["refused"] = {name: ctx.refused("network.rules.set", rules=[rule]) for name, rule in WRONG.items()}
    seen["none"] = ctx.ask("network.rules.set", rules=[])["count"]
    seen["after"] = requests(ctx, site)
    return seen


def failures(seen: dict) -> list[str]:
    ruled, changed = seen["ruled"], seen["ruled"]["changed"]

    def as_first(part: dict) -> bool:
        return all(isinstance(a, dict) and "x-rule" not in a and "accept-language" in a for a in part.values())

    checks = {
        "requests go out before the rules": as_first(seen["before"]),
        "the rules are counted": seen["count"] == len(RULES) and seen["none"] == 0,
        "a blocked request fails": ruled["blocked"] == "failed",
        "a blocked request is logged": (seen["logged"] or {}).get("error") == "ERR_BLOCKED_BY_CLIENT",
        "a header is set": isinstance(changed, dict) and changed.get("x-rule") == "one",
        "a header is removed": isinstance(changed, dict) and "accept-language" not in changed,
        "other requests stay": as_first({"plain": ruled["plain"]}),
        "web sockets keep to the rules": seen["sockets"] == [{"path": "/changed-socket", "rule": "one"}],
        "a navigation keeps to the rules": seen["page"] == "one",
        "wrong rules are refused": set(seen["refused"].values()) == {"invalid_params"},
        "requests go out after the rules": as_first(seen["after"]),
    }
    return [name for name, passed in checks.items() if not passed]


def run(exe: Path, route: Route) -> dict:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-rules-")), route=route)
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
    (args.out / "rules.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    print(*(f"FAIL {problem}" for problem in problems), f"{len(problems)} failures", sep="\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
