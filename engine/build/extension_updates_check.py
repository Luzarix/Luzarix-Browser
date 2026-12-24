"""Chrome's own updater in a profile (WU-B6-03): what it asks the Chrome Web Store about the profile's extensions. The
store is a server of the check on this computer (Chrome's switch `--apps-gallery-update-url`).

Pass: at the start of a profile the engine asks once, about the extension that came from the store and not about the
one of the user's own; the request is that of Chrome's extension updater, names the computer of the profile's model and
carries no cookie; with the network closed nothing arrives and the extensions keep running.

A newer version cannot be given here: Chrome takes one only with the store's signature. That part is tried by hand
(engine/patches/luzarix/80-extensions/README.md).

Usage: python engine/build/extension_updates_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import json
import sys
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import common
from engine_session import Pages
from extensions_check import ID, KEY, Profile
from lbc_host import Route

# The members of Chrome's request (components/update_client/protocol_serializer_json.cc) on a computer of its stable
# channel; the one of a managed computer is there in either case.
MEMBERS = ["@os", "@updater", "acceptformat", "apps", "arch", "dedup", "domainjoined", "hw", "ismachine", "os",
           "prodversion", "protocol", "requestid", "sessionid", "updaterversion"]


def id_of(key: str) -> str:
    """The extension id of a public key, as Chrome makes it."""
    digest = hashlib.sha256(base64.b64decode(key)).hexdigest()[:32]
    return "".join(chr(ord("a") + int(digit, 16)) for digit in digest)


# Another key: the sample's, one digit of its modulus changed.
OWN_KEY = KEY[:100] + ("A" if KEY[100] != "A" else "B") + KEY[101:]


class Store:
    """The update server: keeps every question and has nothing newer."""

    def __init__(self):
        self.asked: list[dict] = []
        owner = self

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                request = json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0))))["request"]
                owner.asked.append({"request": request, "headers": {k.lower(): v for k, v in self.headers.items()}})
                body = answer([app["appid"] for app in request.get("apps", [])]).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json; charset=utf-8")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def log_message(self, *args):
                pass

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @property
    def switch(self) -> str:
        return f"--apps-gallery-update-url=http://127.0.0.1:{self.server.server_port}/service/update2/json"

    def wait(self, seconds: float) -> list[dict]:
        """What was asked, two seconds after the first question or after `seconds`."""
        end = time.monotonic() + seconds
        while not self.asked and time.monotonic() < end:
            time.sleep(0.2)
        time.sleep(2)
        return list(self.asked)

    def close(self) -> None:
        self.server.shutdown()
        self.server.server_close()


def answer(ids: list[str]) -> str:
    apps = [{"appid": one, "status": "ok", "updatecheck": {"status": "noupdate"}} for one in ids]
    return ")]}'\n" + json.dumps({"response": {"protocol": "4.0", "daystart": {"elapsed_days": 7000}, "apps": apps}})


class ClosedRoute(Route):
    """The way out of a profile whose network is closed: a gateway that is not there."""

    def __init__(self):
        self.address, self.token, self.dns = "127.0.0.1:1", "check", "127.0.0.1:1"

    def close(self) -> None:
        pass


def state(listed: list[dict]) -> dict:
    return {one["id"]: [one["version"], one["enabled"]] for one in listed}


def play(profile: Profile, store: Store) -> dict:
    ids = [ID, id_of(OWN_KEY)]
    ctx = profile.start()
    ctx.ask("extensions.install", package={**profile.package("store"), "from_store": True}, enable=True, pin=False)
    own = {**profile.package("own"), "id": id_of(OWN_KEY), "key": OWN_KEY}
    ctx.ask("extensions.install", package=own, enable=True, pin=False)
    seen: dict = {"before": len(store.asked)}
    store.asked.clear()
    ctx = profile.start(extensions=ids)
    seen["asked"], seen["agent"] = store.wait(60), ctx.value("navigator.userAgent")
    seen["listed"] = state(ctx.ask("extensions.list")["extensions"])
    profile.stop()
    store.asked.clear()
    route, profile.route = profile.route, ClosedRoute()
    try:
        ctx = profile.start(extensions=ids)
        seen["closed"], seen["closed listed"] = len(store.wait(15)), state(ctx.ask("extensions.list")["extensions"])
    finally:
        profile.stop()
        profile.route = route
    return seen


def failures(seen: dict, model: dict) -> list[str]:
    asked = seen["asked"][0] if seen["asked"] else {"request": {}, "headers": {}}
    request, headers = asked["request"], asked["headers"]
    device, system = model["device"], request.get("os", {})
    installed = {ID: ["1.2.3", True], id_of(OWN_KEY): ["1.2.3", True]}
    checks = {
        "nothing is asked for a profile without extensions": seen["before"] == 0,
        "it asks once at the start": len(seen["asked"]) == 1,
        "about the store's extension only": [app["appid"] for app in request.get("apps", [])] == [ID],
        "with the version it has": [app["version"] for app in request.get("apps", [])] == ["1.2.3"],
        "as Chrome's extension updater": (request.get("@updater"), request.get("protocol")) == ("chromecrx", "4.0")
        and sorted(request) == MEMBERS and headers.get("x-goog-update-appid") == ID,
        "the system of the model": (request.get("@os"), request.get("arch"), system.get("platform"), system.get("arch"))
        == ("win", "x64", "Windows", "x86_64")
        and system.get("version", "").startswith(f"10.0.{device['os']['build']}."),
        "the memory of the model": request.get("hw", {}).get("physmemory") == device["memory_gb"],
        "a computer of nobody's company": request.get("domainjoined") is False,
        "no cookie": "cookie" not in headers,
        "the browser of the profile's pages": headers.get("user-agent") == seen["agent"],
        "nothing newer changes nothing": seen["listed"] == installed,
        "a closed network lets nothing out": seen["closed"] == 0,
        "a closed network leaves the extensions": seen["closed listed"] == installed,
    }
    return [name for name, passed in checks.items() if not passed]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    pages, route, store = Pages({"/": b"<!doctype html><title>page</title>"}), Route(), Store()
    profile = Profile(args.exe or common.dev_exe(), route, pages.url(""), [store.switch])
    try:
        seen = play(profile, store)
    finally:
        profile.stop()
        store.close()
        route.close()
        pages.close()
    problems = failures(seen, profile.model)
    report = json.dumps({"failures": problems, **seen}, indent=1)
    (args.out / "extension_updates.json").write_text(report, encoding="utf-8")
    print(*(f"FAIL {problem}" for problem in problems), f"{len(problems)} failures", sep="\n")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
