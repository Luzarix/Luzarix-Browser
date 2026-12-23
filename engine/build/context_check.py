"""What the API sets and tells of a running context besides its pages: downloads, site permissions, the network log
(WU-B4-06, WU-B5-05), on an offscreen context of a gateway route.

Pass: every finished request of a page is told with its type, status, cache use or error, and none after the log is
off; a file is saved into the set folder and told from start to end, also one of a type Chrome asks about; a download
in progress tells its progress and can be cancelled; a permission set for an origin is what the page reads, and the
page hears of the change.

Usage: python engine/build/context_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import queue
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import common
from lbc_host import EngineError, Host, Route
from tracer_check import MODEL

PROFILE = "00000000-0000-4000-8000-00000000b406"
FILE = bytes(range(256)) * 400
TOOL = b"not a program" * 100
SLOW_SIZE = 50_000_000
PAGE = b"""<!doctype html><meta charset="utf-8"><title>context</title><script src="/code.js"></script>
<img src="/missing.png"><a id="file" href="/file.bin">file</a><a id="tool" href="/tool.exe">tool</a>
<a id="slow" href="/slow.bin">slow</a><script>
const changes = [];
const state = async (name) => (await navigator.permissions.query({name})).state;
navigator.permissions.query({name: "geolocation"}).then((s) => { window.kept = s; s.onchange = () => changes.push(s.state); });
</script>"""
BODIES = {"/": ("text/html; charset=utf-8", PAGE), "/code.js": ("text/javascript", b"var code = 1;"),
          "/data.json": ("application/json", b"{}"), "/file.bin": ("application/octet-stream", FILE),
          "/tool.exe": ("application/octet-stream", TOOL)}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        path = self.path.split("?")[0]
        if path == "/slow.bin":
            self.slow()
            return
        kind, body = BODIES.get(path, ("text/plain", None))
        self.send_response(404 if body is None else 200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body or b"")))
        self.end_headers()
        self.wfile.write(body or b"")

    def slow(self):
        """A file that never ends while the browser takes it."""
        self.send_response(200)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(SLOW_SIZE))
        self.end_headers()
        try:
            for _ in range(200):
                self.wfile.write(b"x" * 50_000)
                time.sleep(0.2)
        except OSError:
            pass

    def log_message(self, *args):
        pass


class Context:
    def __init__(self, host: Host, page: str):
        self.host, self.page, self.told = host, page, []

    def ask(self, method: str, **params) -> dict:
        return self.host.call(method, {"profile": PROFILE, **params}, timeout=60)

    def value(self, expression: str):
        return self.ask("script.evaluate", page=self.page, expression=expression, world="main")["value"]

    def wait(self, method: str, where=lambda event: True, seconds: float = 20) -> dict | None:
        """The first event told so far, or within `seconds`, that passes `where`."""
        end, at = time.monotonic() + seconds, 0
        while True:
            for name, event in self.told[at:]:
                if name == method and where(event):
                    return event
            at = len(self.told)
            try:
                self.told.append(self.host.events.get(timeout=max(end - time.monotonic(), 0.01)))
            except queue.Empty:
                return None

    def refused(self, method: str, **params) -> str | None:
        try:
            self.ask(method, **params)
        except EngineError as error:
            return error.kind
        return None


def network_log(ctx: Context, site: str) -> dict:
    ctx.ask("network.log.subscribe", enabled=True)
    ctx.ask("pages.navigate", page=ctx.page, url=f"{site}/", wait="load")
    ctx.value("void fetch('/data.json', {method: 'GET'}).then((r) => r.text())")
    ctx.value("void fetch('http://127.0.0.1:1/unsafe').catch(() => 0)")
    paths = {"document": "/", "script": "/code.js", "image": "/missing.png", "xhr": "/data.json", "refused": "/unsafe"}
    seen = {name: ctx.wait("network.request", lambda event, end=path: event["url"].endswith(end), 10)
            for name, path in paths.items()}
    ctx.ask("network.log.subscribe", enabled=False)
    ctx.value("void fetch('/data.json?after')")
    seen["after"] = ctx.wait("network.request", lambda event: event["url"].endswith("?after"), 2)
    return seen


def click(ctx: Context, name: str) -> None:
    """A click of the pointer: without one Chrome asks before a page starts its second download."""
    x, y = ctx.value(f"(({{x, y, width, height}}) => [x + width / 2, y + height / 2])"
                     f"(document.getElementById('{name}').getBoundingClientRect())")
    ctx.ask("input.mouse", page=ctx.page, event={"action": "click", "x": x, "y": y, "button": "left"})


def downloads(ctx: Context, folder: Path) -> dict:
    folder.mkdir(parents=True, exist_ok=True)
    ctx.ask("downloads.set_dir", path=str(folder))
    seen: dict = {"relative folder": ctx.refused("downloads.set_dir", path="downloads"), "progress": None,
                  "cancelled twice": None}
    for name in ("file", "tool", "slow"):
        def of(event: dict, part=f"/{name}.") -> bool:
            return part in event["download"]["url"]
        click(ctx, name)
        started = ctx.wait("download.started", of)
        if name == "slow" and started:
            identity = started["download"]["id"]
            seen["progress"] = ctx.wait("download.progress", lambda event, own=identity: event["id"] == own, 10)
            ctx.ask("downloads.cancel", download=identity)
            seen["cancelled twice"] = ctx.refused("downloads.cancel", download=identity)
        seen[name] = {"started": started, "finished": ctx.wait("download.finished", of)}
    seen["list"] = ctx.ask("downloads.list")["downloads"]
    # What is left of a cancelled file goes a moment later.
    time.sleep(1)
    seen["files"] = {file.name: file.read_bytes() in (FILE, TOOL) for file in folder.iterdir()}
    return seen


def permissions(ctx: Context, site: str) -> dict:
    def put(name: str, state: str) -> None:
        ctx.ask("permissions.set", origin=site, name=name, state=state)

    seen = {"at first": ctx.value("state('geolocation')")}
    for state in ("granted", "denied", "prompt"):
        put("geolocation", state)
        seen[state] = ctx.value("state('geolocation')")
    seen["changes"] = ctx.value("changes")
    put("notifications", "denied")
    seen["notifications"] = ctx.value("Notification.permission")
    put("camera", "granted")
    seen["camera"] = ctx.value("state('camera')")
    seen["no site"] = ctx.refused("permissions.set", origin="about:blank", name="camera", state="granted")
    return seen


def run(exe: Path, route: Route) -> dict:
    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    site = f"http://127.0.0.1:{server.server_port}"
    host = Host(exe, Path(tempfile.mkdtemp(prefix="lb-context-")), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        ctx = Context(host, host.wait_event("page.created", 30)["page"]["id"])
        return {"log": network_log(ctx, site), "downloads": downloads(ctx, host.profile_dir / "saved"),
                "permissions": permissions(ctx, site)}
    finally:
        host.stop()
        server.shutdown()


def log_checks(log: dict) -> dict[str, bool]:
    def told(name: str, **expected) -> bool:
        return bool(log[name]) and all(log[name].get(key) == value for key, value in expected.items())

    return {"the document is logged": told("document", status=200, resource_type="document", method="GET"),
            "a script is logged": told("script", status=200, resource_type="script"),
            "a missing image is logged": told("image", status=404, resource_type="image"),
            "a fetch is logged": told("xhr", status=200, resource_type="xhr"),
            "a failed request is logged": told("refused", status=None) and "error" in log["refused"],
            "the log is off": log["after"] is None}


def download_checks(seen: dict) -> dict[str, bool]:
    def state(name: str) -> str | None:
        return ((seen[name]["finished"] or {}).get("download") or {}).get("state")

    file = (seen["file"]["finished"] or {}).get("download") or {}
    return {"a file is saved": state("file") == "completed" and file.get("received_bytes") == len(FILE),
            "a file has its page": "page" in file,
            "a program is saved": state("tool") == "completed",
            "both files are whole": seen["files"] == {"file.bin": True, "tool.exe": True},
            "progress is told": bool(seen["progress"]) and seen["progress"].get("total_bytes") == SLOW_SIZE,
            "a download is cancelled": state("slow") == "cancelled" and seen["cancelled twice"] == "not_found",
            "the list has the newest first": [Path(item["path"]).name for item in seen["list"]]
            == ["slow.bin", "tool.exe", "file.bin"],
            "a relative folder is refused": seen["relative folder"] == "invalid_params"}


def permission_checks(seen: dict) -> dict[str, bool]:
    return {"the page asks at first": seen["at first"] == "prompt",
            "the page reads what is set": all(seen[state] == state for state in ("granted", "denied", "prompt")),
            "the page hears of changes": seen["changes"] == ["granted", "denied", "prompt"],
            "notifications are denied": seen["notifications"] == "denied",
            "the camera is granted": seen["camera"] == "granted",
            "a page without a site is refused": seen["no site"] == "invalid_params"}


def failures(seen: dict) -> list[str]:
    checks = log_checks(seen["log"]) | download_checks(seen["downloads"]) | permission_checks(seen["permissions"])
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
    (args.out / "context.json").write_text(json.dumps({"failures": problems, **seen}, indent=1), encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
