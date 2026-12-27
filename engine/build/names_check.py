"""Names behind a proxy (ADR 0006): a page opened by its name loads through an HTTP proxy, which carries no datagrams,
and through a SOCKS5 proxy that carries them, and the name is resolved at the proxy's far side, never by this computer.

The engine runs as the service starts it, on the route of a gateway that leads through a test proxy (`lb-test-proxies`
example `gateway_proxied`). Only the resolver behind that proxy knows the site, whose name is made for the run, and only
the proxy reaches its address: the gateway asks no proxy for this computer. The far side is this computer too, so a
query that leaves as a datagram through a SOCKS5 proxy would find the route's DNS endpoint there and seem to work; with
a real proxy it finds nothing. Therefore the proxy may see tunnels only. How often the route refused a datagram socket
is written down and not judged: Chrome opens one to look for IPv6.

Usage: python engine/build/names_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import os
import re
import secrets
import subprocess
import sys
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import EngineError, Host
from reporting_check import certificate
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b30a"
PROXIES = {"http": "an HTTP proxy", "socks5": "a SOCKS5 proxy with UDP"}
# For a slow computer: an engine that cannot resolve the name answers with an error page long before.
PATIENCE = 60
PAGE = b"""<!doctype html><meta charset="utf-8"><title>by name</title>
<script>fetch("/report", {method: "POST", body: JSON.stringify(location.hostname)});</script>"""


class ProxiedRoute:
    """The gateway behind a test proxy, in the place of `lbc_host.Route`; `site` is the one name that exists. A built
    program named in `LB_GATEWAY_PROXIED` starts without cargo."""

    def __init__(self, proxy: str, site: str):
        built = os.environ.get("LB_GATEWAY_PROXIED")
        command = [built] if built else ["cargo", "run", "-q", "-p", "lb-test-proxies", "--example", "gateway_proxied",
                                         "--"]
        self.process = subprocess.Popen([*command, proxy, site], cwd=common.ENGINE.parent / "service", text=True,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        first = json.loads(self.process.stdout.readline())
        self.address, self.token, self.dns, self.resolver, self.site = (
            first[k] for k in ("address", "token", "dns", "resolver", "site"))

    def host_env(self) -> dict[str, str]:
        return {"LUZARIX_GATEWAY": self.address, "LUZARIX_GATEWAY_TOKEN": self.token,
                "LUZARIX_GATEWAY_MODE": "transparent", "LUZARIX_GATEWAY_DNS": self.dns}

    def network(self) -> dict[str, str]:
        return {"gateway": self.address, "token": self.token}

    def close(self) -> dict:
        """Ends the gateway; what the proxy, the resolver behind it and this computer's resolver were asked for."""
        return json.loads(self.process.communicate("", timeout=30)[0])


def opened(host: Host, pages: Pages, url: str) -> tuple[float, str | None]:
    """Seconds until the page of `url` ran, and the error of a page that did not load."""
    page = host.wait_event("page.created", 30)["page"]["id"]
    started = time.monotonic()
    problem = None
    try:
        host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": url, "wait": "load"})
        pages.wait(1, PATIENCE)
    except (EngineError, TimeoutError) as error:
        problem = str(error)
    return round(time.monotonic() - started, 1), problem


def visit(exe: Path, proxy: str, work: Path, log: Path) -> dict:
    """One profile behind `proxy` opens the site by its name."""
    work.mkdir()
    site = f"{secrets.token_hex(6)}.test"
    tls, key = certificate(work)
    pages = Pages({"/": PAGE}, tls=tls)
    route = ProxiedRoute(proxy, site)
    log.unlink(missing_ok=True)
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", "--enable-logging", f"--log-file={log}",
                                          f"--ignore-certificate-errors-spki-list={key}"], route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        seconds, problem = opened(host, pages, f"https://{site}:{pages.server.server_port}/")
    finally:
        host.stop()
        pages.close()
        asked = route.close()
    text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    return {"site": site, "seconds": seconds, "problem": problem, "page": pages.reports, "asked": asked,
            "resolver": route.resolver, "pages_at": f"{route.site}:{pages.server.server_port}",
            "log": sorted(set(re.findall(r"luzarix: (.+)", text)))}


def judged(seen: dict) -> dict[str, bool]:
    asked, site = seen["asked"], seen["site"]
    return {"the page opened by its name loads": seen["page"][:1] == [site],
            "the resolver behind the proxy was asked for the name": f"{site} A" in asked["resolver"],
            "the proxy saw tunnels to the resolver and to the page, no datagram":
            set(asked["proxy"]) == {seen["resolver"], seen["pages_at"]},
            # null: this computer keeps no names (its DNS client service is off), so only the engine's log can tell. A
            # name Chrome's DNS client had no answer for in time is resolved "through the gateway": it stayed there.
            "this computer's resolver never heard the name": asked["system_resolver"] is not True
            and not any(site in line and "through the gateway" not in line for line in seen["log"])}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    work = work_folder("lb-names-")
    seen = {proxy: visit(args.exe or common.dev_exe(), proxy, work / proxy, args.out / f"engine-{proxy}.log")
            for proxy in PROXIES}
    checks = {f"{PROXIES[proxy]}: {name}": passed
              for proxy, run in seen.items() for name, passed in judged(run).items()}
    (args.out / "names.json").write_text(json.dumps({"checks": checks, **seen}, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
