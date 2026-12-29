"""Chrome's background services are silent (docs/reference/network.md "Leak model"): an engine asks for nothing its pages do not.

The engine runs as the service starts it, on a route that leads only to this computer and writes down every name asked
for (`wpad` of a proxy search too) and every address connected to (`local_gateway.py`). Component updates are told to begin at once instead of after a
minute. First the profile stays on an empty page; then a page does what makes Chrome turn to services of its own: text
in another language (translation), misspelled text in an editable field in that language (spelling dictionaries), a
download and a sent password (Safe Browsing), a site with a bad certificate (captive portal detection, network time,
certificate reports). Last, a page the person gave notifications subscribes to push messages; a server of this check
answers in the place of Google's push service.
Pass: nobody asked for any name or address but the pages' own, only the subscription led to the push service, and the
page got an address of the service every stable Chrome has: a build without Google's branding gets a test server's.

Usage: python engine/build/background_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import struct
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host
from local_gateway import LocalRoute
from reporting_check import certificate
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b309"
SITE, BAD_SITE = "work.test", "badcert.test"
PUSH_SERVICE, PUSH_LINE = "android.clients.google.com", "mtalk.google.com"
PUSH_ADDRESS = "https://fcm.googleapis.com/fcm/send/"
# `AndroidCheckinResponse`: stats_ok, android_id and security_token; then the token of a registration.
CHECKED_IN = b"\x08\x01" + b"\x39" + struct.pack("<Q", 4_000_000_000_000_000_001) + b"\x41" + struct.pack("<Q", 7)
TOKEN = b"token=of-the-check"
IDLE_SECONDS, BUSY_SECONDS = 20, 20
PATHS = {"/", "/signed", "/setup.exe"}
PAGE = """<!doctype html><html lang="fr"><meta charset="utf-8"><title>Une page</title>
<p>Bonjour tout le monde. Cette page est écrite en français pour que le navigateur propose de la traduire.</p>
<textarea lang="fr" spellcheck="true" autofocus>Cete frase contiens des fautess.</textarea>
<form action="/signed" target="inside" method="get"><input name="user" value="anna">
<input type="password" name="secret" value="not a real one"><button>OK</button></form><iframe name="inside"></iframe>
<a id="file" href="/setup.exe" download>setup</a>
<script type="module">
document.querySelector("textarea").focus();
document.querySelector("form").requestSubmit();
document.querySelector("#file").click();
fetch("/report", {method: "POST", body: JSON.stringify("the page ran")});
</script></html>""".encode("utf-8")
PUSH_PAGE = b"""<!doctype html><title>push</title><script type="module">
const worker = await navigator.serviceWorker.register("/worker.js");
await navigator.serviceWorker.ready;
const key = Uint8Array.from(atob("BNcRdreALRFXTkOOUHK1EtK2wtaz5Ry4YfYCA/0QTpQtUbVlUls0VJXg7A8u+Ts1XbjhazAkj7I99e8QcYP7DkM="),
  (c) => c.charCodeAt(0));
const subscription = await worker.pushManager.subscribe({userVisibleOnly: true, applicationServerKey: key});
fetch("/report", {method: "POST", body: JSON.stringify(subscription.endpoint)});
</script>"""


def foreign(route: LocalRoute) -> dict[str, list]:
    """The names and addresses that are not the pages' own."""
    own = set(route.addresses.values())
    return {"names": sorted(set(route.names) - {SITE, BAD_SITE}),
            "targets": sorted({f"{address}:{port}" for address, port in route.targets if address not in own})}


def visit(host: Host, pages: Pages) -> None:
    page = host.wait_event("page.created", 30)["page"]["id"]
    host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": f"https://{SITE}/", "wait": "load"})
    pages.wait(1, 60)
    end = time.monotonic() + 60
    while not PATHS <= {r["path"] for r in pages.requests} and time.monotonic() < end:
        time.sleep(0.25)
    try:
        host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": f"https://{BAD_SITE}/", "wait": "load"})
    except EngineError:
        pass  # the certificate error page


def push_service(tls) -> Pages:
    """Stands for Google's push service: takes any browser and gives any subscription the same token."""
    service = Pages({}, tls=tls)
    service.answers = {"/checkin": lambda _: (200, {"Content-Type": "application/x-protobuf"}, CHECKED_IN),
                       "/c2dm/register3": lambda _: (200, {"Content-Type": "text/plain"}, TOKEN)}
    return service


def subscribe(host: Host, route: LocalRoute, pages: Pages) -> dict:
    """The first subscription of a profile: the engine introduces itself to the push service; the page gets an
    address."""
    before = len(pages.reports)
    host.call("permissions.set", {"profile": PROFILE, "origin": f"https://{SITE}", "name": "notifications",
                                  "state": "granted"})
    host.call("pages.open", {"profile": PROFILE, "url": f"https://{SITE}/push"})
    pages.wait(before + 1, 60)
    return {**foreign(route), "address": (pages.reports[before:] or [""])[0]}


def run(exe: Path, work: Path) -> dict:
    (work / "good").mkdir()
    (work / "bad").mkdir()
    tls, key = certificate(work / "good")
    pages = Pages({"/": PAGE, "/signed": b"ok", "/setup.exe": b"MZ" + bytes(4096), "/push": PUSH_PAGE,
                   "/worker.js": b"self.onfetch = () => {};"}, tls=tls)
    unknown = Pages({"/": b"never shown"}, tls=certificate(work / "bad")[0])
    service = push_service(tls)
    route = LocalRoute({SITE: {443: pages.server.server_port}, BAD_SITE: {443: unknown.server.server_port},
                        PUSH_SERVICE: {443: service.server.server_port}})
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", "--component-updater=fast-update",
                                          f"--ignore-certificate-errors-spki-list={key}"], route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        time.sleep(IDLE_SECONDS)
        idle = foreign(route)
        visit(host, pages)
        time.sleep(BUSY_SECONDS)
        busy = foreign(route)
        return {"idle": idle, "busy": busy, "push": subscribe(host, route, pages), "page": pages.reports,
                "asked": sorted(set(route.names)), "paths": sorted({r["path"] for r in pages.requests})}
    finally:
        host.stop()
        for part in (pages, unknown, service, route):
            part.close()


def judged(seen: dict) -> dict[str, bool]:
    silent = {"names": [], "targets": []}
    return {"an idle profile asks for nothing": seen["idle"] == silent,
            "a page that makes Chrome think of its services asks for its own sites only": seen["busy"] == silent,
            "a push subscription asks for the push service only": seen["push"]["targets"] == []
            and PUSH_SERVICE in seen["push"]["names"] and set(seen["push"]["names"]) <= {PUSH_SERVICE, PUSH_LINE},
            "a subscription has the address every stable Chrome gets": seen["push"]["address"].startswith(PUSH_ADDRESS),
            "the page did its part": PATHS <= set(seen["paths"])
            and bool(seen["page"]) and BAD_SITE in seen["asked"]}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    seen = run(args.exe or common.dev_exe(), work_folder("lb-background-"))
    checks = judged(seen)
    (args.out / "background.json").write_text(json.dumps({"checks": checks, **seen}, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
