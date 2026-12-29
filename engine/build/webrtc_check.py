"""WebRTC as Google Chrome shows it to a page (docs/reference/network.md "QUIC and WebRTC"): the engine run the way the
service runs it (a gateway in the transparent mode), a page that gathers candidates against a local STUN server and
connects two connections of its own.

Pass, without a permission: the candidates are Chrome's — the host's address hidden behind one `<uuid>.local` name, the
STUN candidate without the local address, Chrome's types, priorities and order — and two connections of the page
reach each other through their host candidates. With the microphone allowed Chrome shows local addresses: the page
then sees the device model's address and no address of this computer.

`--reference` runs an ordinary Chrome (Chrome for Testing) on the same page and writes its report instead: the
source of `CHROME`. `--without-udp`: the gateway named in `LB_GATEWAY_DIRECT` has a way that carries none (Tor).

Usage: python engine/build/webrtc_check.py --out <folder> [--exe <chrome.exe>] [--reference | --without-udp]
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
from engine_session import Pages, end_processes
from lbc_host import Host, Route
from leak_check import own_addresses
from stun_server import StunServer
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROBE = common.ENGINE / "tests" / "webrtc" / "probe.html"
PROFILE = "00000000-0000-4000-8000-00000000b305"
LAN_ADDRESS = "192.168.1.64"  # the engine's own default; a profile's model names another
MICROPHONE = {"profile": {"default_content_setting_values": {"media_stream_mic": 1}}}
NAME = r"[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\.local"
# Chrome for Testing 159 on the same page (`--reference`, 2026-12-23), as `shape()` writes a candidate.
HOST = "candidate:# 1 udp 2113937151 <name>.local <port> typ host generation 0 ufrag # network-cost 999"
OUTER = ("candidate:# 1 udp 1677729535 <outer> <port> typ srflx raddr 0.0.0.0 rport 0 generation 0 ufrag # "
         "network-cost 999")
CHROME = {"stun": [HOST, OUTER], "plain": [HOST]}
BLOCKED = {"stun": [HOST], "plain": [HOST]}  # in a network that lets no UDP out
# How long a gathering may take. A STUN server that never answers is given up after 39.9 s, by Chrome for Testing 159
# (39 935 ms) as by the engine behind Tor (39 934 ms, both 2026-12-29).
PATIENCE, PATIENCE_WITHOUT_UDP = 12_000, 45_000
# With the microphone allowed: a UDP and an active TCP candidate per interface (the priorities of the first one).
ALLOWED = [f"candidate:# 1 udp 2122260223 {LAN_ADDRESS} <port> typ host",
           f"candidate:# 1 tcp 1518280447 {LAN_ADDRESS} 9 typ host tcptype active"]


def shape(candidate: str) -> str:
    """A candidate without what differs from run to run: foundation, ports, names, ICE user, the outer address."""
    text = re.sub(r"^candidate:\d+", "candidate:#", candidate)
    text = re.sub(r"ufrag \S+", "ufrag #", re.sub(NAME, "<name>.local", text))
    text = re.sub(r"(?<= )(\S+) (\d+) typ srflx", "<outer> <port> typ srflx", text)
    return re.sub(r"(<name>\.local|\d+\.\d+\.\d+\.\d+) (?!0 |9 )\d+", r"\1 <port>", text)


def names(report: dict) -> set[str]:
    return set(re.findall(NAME, json.dumps(report)))


def hidden_checks(report: dict, mine: set[str], expected: dict[str, list[str]] = CHROME) -> dict[str, bool]:
    """A page without permissions."""
    stun, plain, pair = report["stun"], report["plain"], report["connected"]
    text = json.dumps(report)
    return {
        "candidates as Chrome's (STUN)": [shape(c) for c in stun.get("candidates", [])] == expected["stun"],
        "candidates as Chrome's (no server)": [shape(c) for c in plain.get("candidates", [])] == expected["plain"],
        "gathering ends": stun.get("complete") is True and plain.get("complete") is True,
        "one name of the local address": len(names(stun)) == 1,
        "no local address": LAN_ADDRESS not in text and not any(a in text for a in mine),
        "two connections of a page connect": pair.get("echo") == "echo hello"
        and (pair.get("local") or [None])[0] == "host",
    }


def allowed_checks(report: dict, mine: set[str]) -> dict[str, bool]:
    """A page with the microphone allowed: Chrome lists local addresses."""
    shapes = [shape(c).split(" generation")[0] for c in report["plain"].get("candidates", [])]
    return {
        "the microphone is allowed": report["microphone"] == "granted",
        "the model's address only": shapes == ALLOWED,
        "no own address with a permission": not any(a in json.dumps(report) for a in mine),
        "they connect with a permission": report["connected"].get("echo") == "echo hello",
    }


def profile_folder(folder: Path, allowed: bool) -> Path:
    """A new profile's folder, with the microphone allowed when the run asks for it."""
    folder.mkdir(parents=True)
    if allowed:
        (folder / "Preferences").write_text(json.dumps(MICROPHONE), encoding="utf-8")
    return folder


def engine_report(exe: Path, url: str, pages: Pages, allowed: bool) -> dict:
    work = work_folder("lb-webrtc-")
    route = Route(300)
    host = Host(exe, work / "host", route=route)
    try:
        host.start()
        model = json.loads(MODEL.read_text(encoding="utf-8"))
        profile_folder((data := work / "user-data") / "Default", allowed)
        host.open(PROFILE, model, data, [url], restore_session=False)
        return report_of(pages)
    finally:
        host.stop()
        route.close()


def chrome_report(exe: Path, url: str, pages: Pages, allowed: bool) -> dict:
    work = work_folder("lb-webrtc-ref-")
    profile_folder(work / "Default", allowed)
    subprocess.Popen([str(exe), f"--user-data-dir={work}", "--no-first-run", "--no-default-browser-check",
                      "--disable-field-trial-config", url], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        return report_of(pages)
    finally:
        end_processes(work.name)


def report_of(pages: Pages) -> dict:
    count = len(pages.reports) + 1
    if not pages.wait(count, 90):
        raise TimeoutError("the page did not report")
    return pages.reports[-1]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--reference", action="store_true", help="--exe is an ordinary Chrome: only write its report")
    parser.add_argument("--without-udp", action="store_true", help="the gateway's way carries no UDP")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    stun, pages = StunServer(), Pages({"/": PROBE.read_bytes()})
    patience = PATIENCE_WITHOUT_UDP if args.without_udp else PATIENCE
    url = pages.url(f"/?stun=127.0.0.1:{stun.port}&patience={patience}")
    collect = chrome_report if args.reference else engine_report
    try:
        reports = {"hidden": collect(args.exe, url, pages, False)}
        time.sleep(1)
        reports["allowed"] = collect(args.exe, url, pages, True)
    finally:
        stun.close()
        pages.close()
    for report in reports.values():
        for part in ("stun", "plain"):
            report[part]["shapes"] = [shape(c) for c in report[part].get("candidates", [])]
    mine = own_addresses()
    expected = BLOCKED if args.without_udp else CHROME
    checks = {} if args.reference else {**hidden_checks(reports["hidden"], mine, expected),
                                        **allowed_checks(reports["allowed"], mine)}
    (args.out / "webrtc.json").write_text(json.dumps({"reports": reports, "checks": checks}, indent=1), encoding="utf-8")
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
