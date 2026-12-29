"""Failed connections as on a computer's own network (docs/reference/network.md, table of replies): whatever the gateway answers
instead of a connection, the page's address fails with the error a direct connection has. Chrome acts on these errors
(it goes from HTTPS to HTTP after some and not after others), its error page shows them, and a site that asks for
reports of failed connections (Network Error Logging) is told them; an error of a SOCKS proxy names the proxy there.

Usage: python engine/build/network_errors_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import common
from lbc_host import EngineError, Host
from local_gateway import LocalRoute
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b330"
# Site → the gateway's reply and the error it is.
SITES = {
    "broken.example.com": (1, "ERR_CONNECTION_FAILED"),
    "blocked.example.com": (2, "ERR_INTERNET_DISCONNECTED"),
    "nowhere.example.com": (3, "ERR_ADDRESS_UNREACHABLE"),
    "silent.example.com": (4, "ERR_CONNECTION_TIMED_OUT"),
    "closed.example.com": (5, "ERR_CONNECTION_REFUSED"),
    "late.example.com": (6, "ERR_CONNECTION_TIMED_OUT"),
}


def error_of(host: Host, page: str, site: str) -> str:
    try:
        host.call("pages.navigate", {"profile": PROFILE, "page": page, "url": f"https://{site}/"}, timeout=60)
    except EngineError as error:
        return str(error)
    return "it loaded"


def run(exe: Path) -> dict[str, str]:
    route = LocalRoute(dict.fromkeys(SITES, {}), refusals={site: reply for site, (reply, _) in SITES.items()})
    host = Host(exe, work_folder("lb-network-errors-"), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, ["about:blank"],
                  restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        return {site: error_of(host, page, site) for site in SITES}
    finally:
        host.stop()
        route.close()


def failures(seen: dict[str, str]) -> list[str]:
    return [f"{site}: {seen[site]}" for site, (_, error) in SITES.items() if not seen[site].endswith(f"net::{error}")]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    seen = run(args.exe or common.dev_exe())
    problems = failures(seen)
    (args.out / "network_errors.json").write_text(json.dumps({"failures": problems, "seen": seen}, indent=1),
                                                  encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
