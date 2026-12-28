"""What one browser shows a page and a server (`drift_check.py`): every surface's probe and those of
`engine/tests/drift` in every kind of page and worker, the headers of its requests, its TLS and QUIC client hellos. The
same visit for Google's Chrome and for the engine, which opens a profile as the service does. The profile claims to be
Google Chrome on the Windows of this computer, every other surface is left to Chrome's own value: whatever differs is
the engine's doing.
"""

from __future__ import annotations

import functools
import json
import platform
import shutil
import socket
import struct
import threading
import time
from collections.abc import Callable
from pathlib import Path

import client_hello
import common
import widevine_fetch
from engine_session import Pages, Session
from lbc_host import Host, Route
from report_rows import COVERAGE
from surfaces_run import ACCEPT_CH, CONTEXTS, PROFILE, SURFACES, served_pages, tell_missing
from work_folder import work_folder

PROBES = common.ENGINE / "tests" / "drift"
WINDOW = "--window-size=1280,800"
REPORT_WAIT_S = 240
HELLO_WAIT_S = 30
TRIES = 3
NAMED = {"user_agent", "client_hints"}   # the surfaces that make the engine Google Chrome
HELLOS = 3   # over each of TCP and QUIC: a field Chrome draws anew each time shows itself


@functools.cache
def widevine(chrome: str) -> Path:
    """Google's module for protected video: Google Chrome brings it along, the engine gets it from the service."""
    return widevine_fetch.fetch(work_folder("lb-widevine-"), chrome)


class ProfileSession:
    """The engine with one new profile, started over `lbc/1` as the service does. Its model names a device, but only the
    name of the browser and of this Windows is used, and PlayReady where Chrome offers it here (`films`): for the rest
    the pages see Chrome's own values and all else a profile of ours has."""

    def __init__(self, exe: Path, films: bool = False):
        self.kept = NAMED | ({"eme"} if films else set())
        self.folder = work_folder("lb-drift-")
        self.route = Route()
        self.cdm = widevine(widevine_fetch.chrome_version(exe))
        self.host = Host(exe, self.folder / "host", args=["--luzarix-window=visible", WINDOW], route=self.route)

    def start(self, url: str) -> None:
        model = json.loads((SURFACES / "models" / "windows10-gtx1650.json").read_text(encoding="utf-8"))
        build = platform.version().split(".")[-1]
        model["device"]["os"].update(version="11" if int(build) >= 22000 else "10", build=build)
        model["disabled_surfaces"] = sorted(set(COVERAGE) - self.kept)
        shutil.copytree(self.cdm, self.folder / "host" / "WidevineCdm" / self.cdm.name)   # as the service lays it there
        self.host.start()
        self.host.open(PROFILE, model, self.folder / "user-data", [url], restore_session=False,
                       settings={"window_mode": "visible"})

    def stop(self) -> None:
        self.host.stop()
        self.route.close()
        shutil.rmtree(self.folder, ignore_errors=True)


def pages(session: Session | ProfileSession) -> dict:
    """The reports of all contexts and the requests of one visit on a new profile."""
    server = Pages(served_pages(tuple(sorted(PROBES.glob("*.js")))), headers={"/page.html": {"Accept-CH": ACCEPT_CH}})
    other = f"http://localhost:{server.server.server_port}"
    try:
        session.start(server.url(f"/page.html?other={other}"))
        server.wait(len(CONTEXTS), REPORT_WAIT_S)
    finally:
        session.stop()
        tell_missing(server)
        server.close()
    return {"contexts": {report["context"]: report["results"] for report in server.reports},
            "headers": headers_of(server.requests), "port": str(server.server.server_port)}


def headers_of(requests: list[dict]) -> dict:
    """Per page the headers of its first request, from its own site and from another one: their order and what stands
    in them."""
    found: dict[str, dict] = {}
    for request in requests:
        name = request["path"].lstrip("/")
        if request["headers"].get("sec-fetch-site") == "cross-site":
            name += " from another site"
        if request["path"].endswith((".html", ".js")) and name not in found:
            found[name] = {"order": list(request["headers"]), **request["headers"]}
    return found


class Listener:
    """Takes the client hellos that arrive over TCP and QUIC on two local ports, and answers none."""

    def __init__(self) -> None:
        self.hellos: dict[str, list[dict]] = {"tls": [], "quic": [], "datagrams": []}
        self.failed: list[str] = []
        self.tcp = socket.create_server(("127.0.0.1", 0))
        self.udp = [socket.socket(family, socket.SOCK_DGRAM) for family in (socket.AF_INET, socket.AF_INET6)]
        self.udp[0].bind(("127.0.0.1", 0))
        self.udp[1].bind(("::1", self.udp[0].getsockname()[1]))   # `localhost` is this one first
        for work, arguments in ((self.take_tcp, ()), *((self.take_udp, (own,)) for own in self.udp)):
            threading.Thread(target=work, args=arguments, daemon=True).start()

    def take_tcp(self) -> None:
        while True:
            try:
                client, _ = self.tcp.accept()
            except OSError:
                return   # closed
            with client:
                client.settimeout(3)
                data = b""
                try:
                    while len(data) < 5 or len(data) < 5 + struct.unpack(">H", data[3:5])[0]:
                        part = client.recv(65536)
                        if not part:
                            break
                        data += part
                    if data[:1] == b"\x16":
                        self.hellos["tls"].append(client_hello.client_hello(data[5:]))
                except (OSError, struct.error, IndexError) as error:
                    self.failed.append(f"tls: {type(error).__name__}")

    def take_udp(self, own: socket.socket) -> None:
        flows: dict[tuple, dict[int, bytes]] = {}
        while True:
            try:
                data, sender = own.recvfrom(65536)
            except ConnectionResetError:
                continue   # Windows tells of a client that is gone
            except OSError:
                return   # closed
            if not data[0] & 0x80:
                continue
            try:
                datagram = client_hello.first_datagram(data)
            except (KeyError, IndexError, ValueError) as error:
                self.failed.append(f"quic: {type(error).__name__}")
                continue
            self.hellos["datagrams"].append(datagram.fields)
            pieces = flows.setdefault(sender, {})
            pieces.update(datagram.pieces)
            if message := client_hello.joined(pieces):
                self.hellos["quic"].append(client_hello.client_hello(message))
                flows[sender] = {}

    def enough(self) -> bool:
        return all(len(self.hellos[kind]) >= HELLOS for kind in ("tls", "quic"))

    def close(self) -> None:
        for own in (self.tcp, *self.udp):
            own.close()


def hellos(exe: Path, switches: list[str]) -> dict:
    """The client hellos of a page that asks two servers again and again."""
    listener = Listener()
    plain, quic = listener.tcp.getsockname()[1], listener.udp[0].getsockname()[1]
    page = (f"<!doctype html><title>hello</title><script>let n = 0; setInterval(() => {{ n += 1;"
            f"fetch('https://localhost:{plain}/' + n).catch(() => 0);"
            f"fetch('https://localhost:{quic}/' + n).catch(() => 0); }}, 700);</script>")
    server = Pages({"/": page.encode()})
    session = Session(exe, [WINDOW, "--enable-quic", f"--origin-to-force-quic-on=localhost:{quic}", *switches])
    try:
        session.start(server.url("/"))
        end = time.monotonic() + HELLO_WAIT_S
        while not listener.enough() and time.monotonic() < end:
            time.sleep(0.2)
    finally:
        session.stop()
        listener.close()
        server.close()
    return {**listener.hellos, "failed": listener.failed}


def observe(exe: Path, switches: list[str], visits: int,
            opened: Callable[[], ProfileSession] | None = None) -> list[dict]:
    """Several visits, by `opened` or by a plain start: what differs between two visits of one browser says nothing
    about another one."""
    seen: list[dict] = []
    for _ in range(visits * TRIES):
        started = time.monotonic()
        session = opened() if opened else Session(exe, [WINDOW, *switches])
        visit = {**pages(session), "hellos": hellos(exe, switches)}
        whole = len(visit["contexts"]) == len(CONTEXTS) and visit["hellos"]["tls"] and visit["hellos"]["quic"]
        common.log(f"{exe}: {len(visit['contexts'])} contexts, {len(visit['hellos']['tls'])} + "
                   f"{len(visit['hellos']['quic'])} hellos, failed {visit['hellos']['failed']}, "
                   f"{time.monotonic() - started:.0f} s{'' if whole else ': not whole, once more'}")
        seen += [visit] if whole else []
        if len(seen) == visits:
            return seen
    raise SystemExit(f"{exe} did not show everything in {visits * TRIES} visits")
