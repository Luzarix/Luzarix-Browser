"""The leak suite (docs/reference/network.md "Leak tests"): the engine run the way the service runs it — a gateway in
the transparent mode (ADR 0006), the route in the host's environment and `contexts.open` over `lbc/1` (ADR 0008) —
then a WebRTC page against a local STUN server and a scripted browsing session over real sites while the socket
tables of every engine process are sampled.

Pass: no engine TCP connection to anything but the gateway and its DNS endpoint, engine UDP sockets only on loopback,
no system resolver call and no refused connection in the engine's log, the names asked by Chrome's own DNS client to the
end of the session (but those the resolver itself fails for, and those that ran out while the network process stood
still, `name_reasons.py`), WebRTC candidates without any address of this computer, every STUN request sent by the
gateway's relay (not by an engine process), and the device model's network as the own address of a TCP connection to a
TURN server (a loopback address would tell a local proxy).

`--without-udp`: the gateway named in `LB_GATEWAY_DIRECT` has a way that carries none (Tor: the example `gateway_tor`
of `lb-test-proxies`). Then no STUN request may arrive at all.

Usage: python engine/build/leak_check.py --out <folder> [--exe <chrome.exe>] [--minutes 10] [--without-udp]
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from pathlib import Path

import common
import dns_probe
import name_reasons
from closed_network_check import sockets, start_gateway
from engine_session import Pages, processes
from lbc_host import Host, open_params
from stun_server import StunServer
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
SITES = ["https://www.wikipedia.org/", "https://example.com/", "https://www.cloudflare.com/", "https://github.com/",
         "https://www.bbc.com/", "https://www.youtube.com/", "https://www.google.com/", "https://www.amazon.com/",
         "https://www.reddit.com/", "https://www.mozilla.org/", "https://stackoverflow.com/", "https://www.yahoo.com/"]
# Names Chrome's own DNS client may leave to its fallback in a whole session, on a slow computer. More means that the
# gateway's DNS endpoint stopped answering or answered in a way Chrome does not take (2026-12-27: more than 512 bytes
# over UDP): such an engine learns no HTTPS record (ECH, HTTP/3).
FALLBACKS = 2
LAN_NETWORK = "192.168.1.x"  # the engine's default address as Chrome writes it in an ICE error
WINDOWS_PORTS = range(49152, 65536)  # what Windows gives the connections of a computer
STUN_PAGE = """<!doctype html><script>(async () => {{
  const pc = new RTCPeerConnection({{iceServers: [{{urls: "stun:127.0.0.1:{port}"}},
    {{urls: "turn:example.com:80?transport=tcp", username: "a", credential: "b"}}]}});
  const found = [], own = [], ports = [];
  // A web server is no TURN server: the error of its TCP connection names the connection's own address and port.
  const failed = new Promise((done) => {{
    pc.onicecandidateerror = (e) => {{
      if (e.url.startsWith("turn")) {{ own.push(e.address); ports.push(e.port); done(); }}
    }};
  }});
  pc.onicecandidate = (e) => {{ if (e.candidate) found.push(e.candidate.candidate); }};
  pc.createDataChannel("x");
  await pc.setLocalDescription(await pc.createOffer());
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  await Promise.all([wait(6000), Promise.race([failed, wait(20000)])]);
  await fetch("/report", {{method: "POST", body: JSON.stringify({{candidates: found, own, ports}})}});
}})()</script>"""


def own_addresses() -> set[str]:
    """Every address of this computer except loopback."""
    script = "Get-NetIPAddress | ForEach-Object { $_.IPAddress }"
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True).stdout
    return {a.split("%")[0] for a in out.split() if a not in ("127.0.0.1", "::1")}


def owner(command: str, port: int) -> int | None:
    """The process that owns a local port (`Get-NetUDPEndpoint` or a listening `Get-NetTCPConnection`)."""
    script = f"({command} -LocalPort {port} -ErrorAction SilentlyContinue | Select-Object -First 1).OwningProcess"
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True).stdout
    return int(out.strip()) if out.strip().isdigit() else None


def browse(host: Host, profile: str, minutes: float) -> list[dict]:
    """Visits the sites in turn until `minutes` pass, sampling the engine's sockets all the time."""
    seen: list[dict] = []
    end, index = time.monotonic() + minutes * 60, 0
    while time.monotonic() < end:
        url = SITES[index % len(SITES)]
        index += 1
        try:
            host.call("pages.navigate", {"profile": profile, "url": url, "timeout_ms": 30000}, timeout=40)
        except Exception as problem:  # a slow or refusing site is no leak; the sampling goes on
            seen.append({"kind": "note", "problem": f"{url}: {problem}"})
        stay = time.monotonic() + 20
        while time.monotonic() < min(stay, end):
            seen += sockets({p["ProcessId"] for p in processes(host.host_dir.name)})
    return seen


def names_of_the_fallback(log: str) -> list[str]:
    """The names Chrome's own DNS client gave up. WebRTC writes a name with a period at its end and asks for IPv6
    addresses too: Chrome drops them on a network without IPv6 and asks once more, so these do not count."""
    found = re.findall(r"luzarix: resolved (\S+) through the gateway", log)
    return sorted({name for name in found if not name.endswith(".")})


def verdict(seen: list[dict], allowed: set[str], log: str, report: dict, stun: StunServer,
            owners: list[int], gateway_pid: int | None, mine: set[str], excused: set[str] = frozenset()) -> dict:
    """`gateway_pid`: who asks the STUN server; `None` when nobody may."""
    candidates, own, ports = (report.get(kind, []) for kind in ("candidates", "own", "ports"))
    remotes = sorted({s["remote"] for s in seen if s.get("kind") == "tcp" and s["state"] != "Bound"})
    udp = sorted({s["local"] for s in seen if s.get("kind") == "udp"})
    refusals = {kind: len(re.findall(f"luzarix: refused {kind}", log))
                for kind in ("a connection", "a UDP socket", "the system resolver")}
    fallbacks = names_of_the_fallback(log)
    leaked = sorted(a for a in mine if any(a in c for c in candidates))
    asked = ({"no stun request leaves": not stun.sources} if gateway_pid is None else
             {"stun asked by the gateway": bool(owners) and owners == [gateway_pid]})
    checks = {"tcp only to the gateway": all(r in allowed for r in remotes),
              "udp only on loopback": all(u.startswith(("127.0.0.1:", "[::1]:", "::1:")) for u in udp),
              "no refused attempt": not any(refusals.values()),
              "Chrome's own DNS client asks for the names": len(set(fallbacks) - excused) <= FALLBACKS,
              "webrtc gathered": bool(candidates), "no own address in candidates": not leaked,
              "a TCP connection's own address is the model's": set(own) == {LAN_NETWORK},
              "its port is one Windows gives": bool(ports) and all(port in WINDOWS_PORTS for port in ports), **asked}
    return {"tcp_remotes": remotes, "udp_locals": udp, "refusals": refusals, "names_of_the_fallback": fallbacks,
            "candidates": candidates, "tcp_own_address": own, "tcp_own_port": ports, "leaked_addresses": leaked,
            "stun_sources": stun.sources, "stun_owners": owners, "checks": checks}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--minutes", type=float, default=10)
    parser.add_argument("--without-udp", action="store_true", help="the gateway's way carries no UDP")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    work = work_folder("lb-leaks-")
    gateway, address, token, dns = start_gateway(seconds=int(args.minutes * 60) + 180)
    endpoint = (dns.rsplit(":", 1)[0], int(dns.rsplit(":", 1)[1]))
    gateway_pid = owner("Get-NetTCPConnection -State Listen", int(address.rsplit(":", 1)[1]))
    stun = StunServer()
    pages = Pages({"/stun": STUN_PAGE.format(port=stun.port).encode()})
    log = args.out / "engine.log"
    log.unlink(missing_ok=True)
    env = {"LUZARIX_GATEWAY": address, "LUZARIX_GATEWAY_TOKEN": token, "LUZARIX_GATEWAY_MODE": "transparent",
           "LUZARIX_GATEWAY_DNS": dns}
    net_log = work / "net.json"
    host = Host(args.exe, work / "host", args=["--luzarix-window=offscreen", "--enable-logging", f"--log-file={log}",
                                               f"--log-net-log={net_log}"], env=env)
    profile = "00000000-0000-4000-8000-00000000b309"
    watch = dns_probe.Watch(endpoint)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        host.call("contexts.open", open_params(profile, model, work / "user-data", [pages.url("/stun")],
                                               network={"gateway": address, "token": token}, restore_session=False))
        pages.wait(1, 60)
        # Who sent the STUN requests, asked while the gateway still holds its relay sockets.
        stun_owners = sorted({owner("Get-NetUDPEndpoint", port) or 0 for _, port in stun.sources})
        seen = browse(host, profile, args.minutes)
    finally:
        host.stop()
        stun.close()
        pages.close()
        watched = watch.close()
        text = log.read_text(encoding="utf-8", errors="replace") if log.exists() else ""
        given_up = names_of_the_fallback(text)
        answers = dns_probe.answers(endpoint, given_up)
        gateway.terminate()
    report = pages.reports[0] if pages.reports else {}
    why = name_reasons.reasons(net_log, set(given_up))
    asker = None if args.without_udp else gateway_pid
    result = verdict(seen, {address, dns}, text, report, stun, stun_owners, asker, own_addresses(),
                     dns_probe.unanswerable(answers) | name_reasons.held_up(why))
    result |= {"dns_endpoint": watched, "answers_for_the_fallback": answers, "reasons_for_the_fallback": why}
    result["notes"] = [s["problem"] for s in seen if s.get("kind") == "note"]
    (args.out / "leaks.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    for name, passed in result["checks"].items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(result["checks"].values()) else 1


if __name__ == "__main__":
    sys.exit(main())
