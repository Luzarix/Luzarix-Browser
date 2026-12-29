"""The engine's end of its connections to the gateway (docs/reference/network.md): a loopback address of its own, ports outside
the range Windows gives to every program of the computer, none twice. Windows refuses some of the random ports Chrome
asks for otherwise, the more the more connections the computer has, and each refusal is a request, a worker or a page of
a profile that fails.

A page asks for many small answers, each over a connection of its own; the route notes where each came from.

Usage: python engine/build/own_ports_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host
from local_gateway import LocalRoute
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000b331"
REQUESTS, AT_ONCE, SECONDS = 400, 4, 60
PORTS = range(32768, 49152)  # Windows gives 49152-65535
PAGE = f"""<!doctype html><meta charset="utf-8"><title>ports</title><script type="module">
let asked = 0;
const failed = [];
await Promise.all(Array.from({{length: {AT_ONCE}}}, async () => {{
  while (asked < {REQUESTS}) {{
    const number = asked++;
    try {{ await (await fetch(`/small?${{number}}`, {{cache: "no-store"}})).text(); }} catch {{ failed.push(number); }}
  }}
}}));
await fetch("/report", {{method: "POST", body: JSON.stringify(failed)}});
</script>""".encode()


def run(exe: Path) -> tuple[list[int] | None, list[tuple[str, int]]]:
    """The requests that failed (none when the page never reported) and the ends of all connections."""
    pages, route = Pages({"/": PAGE, "/small": b"ok"}), LocalRoute({})
    host = Host(exe, work_folder("lb-own-ports-"), route=route)
    try:
        host.start()
        host.open(PROFILE, json.loads(MODEL.read_text(encoding="utf-8")), host.profile_dir, [pages.url("/")],
                  restore_session=False)
        return (pages.reports[0] if pages.wait(1, SECONDS) else None), list(route.peers)
    finally:
        host.stop()
        route.close()
        pages.close()


def failures(failed: list[int] | None, peers: list[tuple[str, int]]) -> list[str]:
    if failed is None:
        return ["the page never reported"]
    addresses, ports = {address for address, _ in peers}, [port for _, port in peers]
    strange = [port for port in ports if port not in PORTS]
    checks = {f"{len(failed)} of {REQUESTS} requests failed": failed,
              f"only {len(peers)} connections": len(peers) < REQUESTS,
              f"not one address of its own: {sorted(addresses)}": len(addresses) != 1 or "127.0.0.1" in addresses,
              f"{len(strange)} ports of Windows' choice": strange,
              f"{len(ports) - len(set(ports))} ports came again": len(ports) != len(set(ports))}
    return [problem for problem, holds in checks.items() if holds]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    failed, peers = run(args.exe or common.dev_exe())
    problems = failures(failed, peers)
    (args.out / "own_ports.json").write_text(json.dumps({"failures": problems, "failed": failed, "peers": peers}),
                                             encoding="utf-8")
    for problem in problems:
        print(f"FAIL {problem}")
    print(f"{len(problems)} failures")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
