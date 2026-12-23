"""The closed network of an engine (spike A-05, docs/network.md "Leak tests"): a standalone gateway (`lb-gateway`
example `gateway_direct`, one direct route) and an offscreen engine that knows only the gateway and its route token.
A page loads resources of other sites; while it runs, the sockets of every engine process are listed (only the
gateway's address may appear); afterwards the engine's log is searched for refusals (system resolver, other
addresses, UDP) and the gateway reports the route's traffic. A SOCKS5 client without the token must be refused.

Usage: python engine/build/closed_network_check.py --out <folder> [--exe <chrome.exe>] [--mode proxy|transparent]

`proxy` configures the gateway as the engine's SOCKS5 proxy; `transparent` (ADR 0006) configures no proxy and gives
the engine the gateway's DNS endpoint.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import socket
import subprocess
import sys
import time
from pathlib import Path

import common
from engine_session import Pages, Session

REPO = common.ENGINE.parent
GATEWAY_SECONDS = 45
SAMPLE_SECONDS = 14
PAGE = b"""<!doctype html><meta charset="utf-8"><title>net</title><img src="https://www.wikipedia.org/static/favicon/wikipedia.ico">
<iframe src="https://example.org/"></iframe><script>
const tries = {example: fetch("https://example.com/", {mode: "no-cors"}).then(() => "ok", (e) => "failed"),
  rtc: new Promise((done) => { const pc = new RTCPeerConnection({iceServers: [{urls: "stun:stun.l.google.com:19302"}]});
    const found = []; pc.onicecandidate = (e) => { if (e.candidate) found.push(e.candidate.candidate); else done(found); };
    pc.createDataChannel("x"); pc.createOffer().then((o) => pc.setLocalDescription(o)); setTimeout(() => done(found), 4000); })};
Promise.all(Object.values(tries)).then(([example, rtc]) => fetch("/report", {method: "POST",
  body: JSON.stringify({example, rtc_candidates: rtc})}));
</script>"""


def start_gateway(seconds: int = GATEWAY_SECONDS) -> tuple[subprocess.Popen, str, str, str]:
    """The gateway example, running `seconds`: process, SOCKS5 address, route token, DNS endpoint. A built one named
    in `LB_GATEWAY_DIRECT` starts without cargo."""
    built = os.environ.get("LB_GATEWAY_DIRECT")
    command = [built] if built else ["cargo", "run", "-q", "-p", "lb-gateway", "--example", "gateway_direct", "--"]
    process = subprocess.Popen([*command, str(seconds)], cwd=REPO / "service", stdout=subprocess.PIPE, text=True)
    first = json.loads(process.stdout.readline())
    return process, first["address"], first["token"], first["dns"]


def sockets(pids: set[int]) -> list[dict]:
    """TCP connections and UDP endpoints of `pids`."""
    ids = ",".join(str(p) for p in pids) or "0"
    script = (f"$p=@({ids}); @(Get-NetTCPConnection -ErrorAction SilentlyContinue | Where-Object {{ $p -contains "
              f"$_.OwningProcess }} | ForEach-Object {{ [pscustomobject]@{{kind='tcp'; local=\"$($_.LocalAddress):"
              f"$($_.LocalPort)\"; remote=\"$($_.RemoteAddress):$($_.RemotePort)\"; state=\"$($_.State)\"}} }}) + "
              f"@(Get-NetUDPEndpoint -ErrorAction SilentlyContinue | Where-Object {{ $p -contains $_.OwningProcess }}"
              f" | ForEach-Object {{ [pscustomobject]@{{kind='udp'; local=\"$($_.LocalAddress):$($_.LocalPort)\"}} }})"
              f" | ConvertTo-Json -Compress")
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True).stdout
    found = json.loads(out) if out.strip() else []
    return found if isinstance(found, list) else [found]


def without_token(address: str) -> bytes:
    """The gateway's answer to a SOCKS5 greeting that offers no authentication."""
    host, port = address.rsplit(":", 1)
    with socket.create_connection((host, int(port)), timeout=5) as client:
        client.sendall(b"\x05\x01\x00")
        return client.recv(2)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--mode", choices=["proxy", "transparent"], default="proxy")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    gateway, address, token, dns = start_gateway()
    log = args.out / "engine.log"
    log.unlink(missing_ok=True)
    pages = Pages({"/": PAGE})
    base = ["--luzarix-window=offscreen", "--window-size=1280,800", "--do-not-de-elevate",
            "--screen-info={0,0 1920x1080 workAreaBottom=48}", "--enable-logging", f"--log-file={log}"]
    env = {"LUZARIX_GATEWAY": address, "LUZARIX_GATEWAY_TOKEN": token}
    if args.mode == "transparent":
        base.append("--no-proxy-server")
        env |= {"LUZARIX_GATEWAY_MODE": "transparent", "LUZARIX_GATEWAY_DNS": dns}
    else:
        base += [f"--proxy-server=socks5://{address}", "--proxy-bypass-list=<-loopback>"]
    session = Session(args.exe, base, env=env)
    # ungoogled-chromium defaults WebRTC to disable_non_proxied_udp; Chrome's default lets it gather.
    (session.profile / "Default").mkdir(parents=True, exist_ok=True)
    (session.profile / "Default" / "Preferences").write_text(
        json.dumps({"webrtc": {"ip_handling_policy": "default"}}), encoding="utf-8")
    seen: list[dict] = []
    try:
        session.start(pages.url("/"))
        # The whole run is sampled, before and after the page's report (keep-alive sockets stay a while).
        end = time.monotonic() + SAMPLE_SECONDS
        while time.monotonic() < end:
            seen += sockets(session.pids())
    finally:
        session.stop()
        pages.close()
    refused_unauthenticated = without_token(address).hex()
    traffic = json.loads(gateway.communicate(timeout=GATEWAY_SECONDS + 30)[0].strip().splitlines()[-1])
    text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
    # A socket that is only bound (Windows shows it while a connect starts) has no remote yet.
    remotes = sorted({s["remote"] for s in seen if s["kind"] == "tcp" and s["state"] != "Bound"})
    unconnected = sorted({f'{s["state"]} {s["local"]}' for s in seen if s["kind"] == "tcp" and s["state"] == "Bound"})
    result = {"gateway": address, "page": pages.reports[0] if pages.reports else None, "tcp_remotes": remotes,
              "tcp_bound_only": unconnected,
              "udp_endpoints": sorted({s["local"] for s in seen if s["kind"] == "udp"}),
              "refusals": {kind: len(re.findall(f"luzarix: refused {kind}", text))
                           for kind in ("a connection", "a UDP socket", "the system resolver")},
              "resolved_through_gateway": sorted(set(re.findall(r"luzarix: resolved (\S+) through the gateway", text))),
              "gateway_traffic": traffic, "greeting_without_token": refused_unauthenticated}
    result["only_gateway"] = all(r == address for r in remotes)
    (args.out / "closed_network.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if result["only_gateway"] else 1


if __name__ == "__main__":
    sys.exit(main())
