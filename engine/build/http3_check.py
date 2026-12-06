"""HTTP/3 like a real Chrome (WU-A-05b, ADR 0006): a page fetches resources of HTTP/3 sites several times and reports
the protocol of each (`nextHopProtocol`; the resources allow timing to every origin). `reference` runs the engine on
this computer's network without a gateway; `transparent` runs it in the transparent mode through a standalone gateway
(`lb-gateway` example `gateway_direct`, with its DNS endpoint) and also audits the engine's sockets and log as
`closed_network_check.py` does.

Usage: python engine/build/http3_check.py --mode reference|transparent --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import time
from pathlib import Path

import common
from closed_network_check import sockets, start_gateway
from engine_session import Pages, Session

URLS = ["https://cdnjs.cloudflare.com/ajax/libs/jquery/3.7.1/jquery.min.js",
        "https://fonts.gstatic.com/s/roboto/v30/KFOmCnqEu92Fr1Mu4mxK.woff2"]
ROUNDS = 4
PAGE = ("""<!doctype html><meta charset="utf-8"><title>h3</title><script>
const urls = URLS, rounds = ROUNDS;
(async () => {
  const seen = [];
  for (let round = 0; round < rounds; round++) {
    for (const url of urls) {
      const target = url + "?r=" + round;
      try { await (await fetch(target, {mode: "cors", cache: "no-store"})).arrayBuffer(); }
      catch (e) { seen.push({url, round, error: String(e)}); continue; }
      // The timing entry is added after the body ends.
      await new Promise((done) => setTimeout(done, 100));
      const entry = performance.getEntriesByName(target).pop();
      seen.push({url, round, protocol: entry ? entry.nextHopProtocol : null});
    }
    await new Promise((done) => setTimeout(done, 1500));
  }
  fetch("/report", {method: "POST", body: JSON.stringify(seen)});
})();
</script>""").replace("URLS", json.dumps(URLS)).replace("ROUNDS", str(ROUNDS)).encode()
ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--do-not-de-elevate"]


def run(exe: Path, out: Path, mode: str) -> dict:
    env, args, gateway = None, [*ARGS], None
    log = out / f"engine-{mode}.log"
    log.unlink(missing_ok=True)
    args += ["--enable-logging", f"--log-file={log}"]
    if mode == "transparent":
        gateway, address, token, dns = start_gateway()
        env = {"LUZARIX_GATEWAY": address, "LUZARIX_GATEWAY_TOKEN": token, "LUZARIX_GATEWAY_MODE": "transparent",
               "LUZARIX_GATEWAY_DNS": dns}
        args.append("--no-proxy-server")
    pages = Pages({"/": PAGE})
    session = Session(exe, args, env=env)
    seen: list[dict] = []
    try:
        session.start(pages.url("/"))
        end = time.monotonic() + 45
        while time.monotonic() < end and not pages.reports:
            seen += sockets(session.pids())
    finally:
        session.stop()
        pages.close()
    text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    result = {"mode": mode, "fetches": pages.reports[0] if pages.reports else None,
              "refusals": len(re.findall("luzarix: refused", text)),
              "system_resolver": len(re.findall("luzarix: resolved", text))}
    if gateway:
        gateway.kill()
        remotes = {s["remote"] for s in seen if s["kind"] == "tcp" and s["state"] != "Bound"}
        result["tcp_remotes"] = sorted(remotes)
        result["udp_endpoints"] = sorted({s["local"] for s in seen if s["kind"] == "udp"})
    return result


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path,
                        default=common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe")
    parser.add_argument("--mode", choices=["reference", "transparent"], required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    result = run(args.exe, args.out, args.mode)
    (args.out / f"http3-{args.mode}.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0


if __name__ == "__main__":
    sys.exit(main())
