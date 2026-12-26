"""A route that leads nowhere but to this computer's test pages: the gateway's two loopback endpoints (SOCKS5 with the
route's token, DNS) without a network behind them. It takes the place of `lbc_host.Route` in a check that must know
every name an engine asks for and every address it connects to, or that needs pages under names and usual ports.

`sites` are the names that exist, each with the ports it answers on and the local port behind each
(`{"shop.test": {443: port}}`); each gets a loopback address of its own. Any other name is answered "no such name". Pages
named by 127.0.0.1 and their port are reached as they are. A site in `refusals` gets the SOCKS5 reply named there. UDP
and names asked of the way out are refused, as on a route through an ordinary HTTP proxy.
"""

from __future__ import annotations

import ipaddress
import secrets
import socket
import struct
import threading

SOCKS_OK, SOCKS_REFUSED, SOCKS_NOT_SUPPORTED = 0, 5, 7
CONNECT, RESOLVE = 1, 0xF0  # RESOLVE: Tor's extension, what the engine asks instead of the system resolver
TYPE_A = 1
NO_SUCH_NAME = 3


def question(query: bytes) -> tuple[str, int, int]:
    """Name, type and end of the first question of a DNS query."""
    labels, at = [], 12
    while query[at]:
        labels.append(query[at + 1:at + 1 + query[at]].decode("ascii", "replace"))
        at += 1 + query[at]
    kind = struct.unpack("!H", query[at + 1:at + 3])[0]
    return ".".join(labels).lower(), kind, at + 5


def dns_answer(query: bytes, address: str | None) -> bytes:
    """`address` for an existing name, nothing for its other records; "no such name" without one."""
    _name, kind, end = question(query)
    found = address is not None and kind == TYPE_A
    flags = 0x8180 | (0 if address else NO_SUCH_NAME)
    head = query[:2] + struct.pack("!HHHHH", flags, 1, int(found), 0, 0) + query[12:end]
    return head + (struct.pack("!HHHIH", 0xC00C, TYPE_A, 1, 60, 4) + socket.inet_aton(address) if found else b"")


def read_exactly(connection: socket.socket, size: int) -> bytes:
    data = b""
    while len(data) < size:
        part = connection.recv(size - len(data))
        if not part:
            raise ConnectionError("closed")
        data += part
    return data


def pump(source: socket.socket, target: socket.socket) -> None:
    try:
        while data := source.recv(65536):
            target.sendall(data)
    except OSError:
        pass
    for side in (source, target):
        try:
            side.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass


class LocalRoute:
    """The endpoints, open until `close`; `names` are the names asked for, `targets` the addresses connected to, `peers`
    the engine's end of each connection."""

    def __init__(self, sites: dict[str, dict[int, int]], refusals: dict[str, int] | None = None):
        self.sites = sites
        self.refusals = refusals or {}
        self.addresses = {name: f"127.1.0.{number}" for number, name in enumerate(sites, 1)}
        self.names: list[str] = []
        self.targets: list[tuple[str, int]] = []
        self.peers: list[tuple[str, int]] = []
        self.token = secrets.token_hex(16)
        self._gateway = socket.create_server(("127.0.0.1", 0))
        self._dns_tcp, self._dns_udp = self._dns_sockets()
        for serve in (self._serve_gateway, self._serve_dns_tcp, self._serve_dns_udp):
            threading.Thread(target=serve, daemon=True).start()

    @staticmethod
    def _dns_sockets() -> tuple[socket.socket, socket.socket]:
        """TCP and UDP on one port."""
        while True:
            tcp = socket.create_server(("127.0.0.1", 0))
            udp = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
            try:
                udp.bind(tcp.getsockname())
                return tcp, udp
            except OSError:
                tcp.close()
                udp.close()

    @property
    def address(self) -> str:
        return f"127.0.0.1:{self._gateway.getsockname()[1]}"

    def host_env(self) -> dict[str, str]:
        return {"LUZARIX_GATEWAY": self.address, "LUZARIX_GATEWAY_TOKEN": self.token,
                "LUZARIX_GATEWAY_MODE": "transparent",
                "LUZARIX_GATEWAY_DNS": f"127.0.0.1:{self._dns_tcp.getsockname()[1]}"}

    def network(self) -> dict[str, str]:
        return {"gateway": self.address, "token": self.token}

    def close(self) -> None:
        for endpoint in (self._gateway, self._dns_tcp, self._dns_udp):
            endpoint.close()

    def _answer(self, query: bytes) -> bytes:
        name = question(query)[0]
        self.names.append(name)
        return dns_answer(query, self.addresses.get(name))

    def _serve_dns_udp(self) -> None:
        while True:
            try:
                query, source = self._dns_udp.recvfrom(4096)
                self._dns_udp.sendto(self._answer(query), source)
            except ConnectionResetError:  # an earlier answer met a closed port
                continue
            except OSError:
                return

    def _serve_dns_tcp(self) -> None:
        self._accept(self._dns_tcp, self._dns_connection)

    def _dns_connection(self, connection: socket.socket) -> None:
        while True:
            answer = self._answer(read_exactly(connection, struct.unpack("!H", read_exactly(connection, 2))[0]))
            connection.sendall(struct.pack("!H", len(answer)) + answer)

    def _serve_gateway(self) -> None:
        self._accept(self._gateway, self._session)

    @staticmethod
    def _accept(endpoint: socket.socket, serve) -> None:
        def handle(connection: socket.socket) -> None:
            with connection:
                try:
                    serve(connection)
                except (OSError, IndexError, struct.error):
                    pass

        while True:
            try:
                connection, _ = endpoint.accept()
            except OSError:
                return
            threading.Thread(target=handle, args=(connection,), daemon=True).start()

    def _session(self, connection: socket.socket) -> None:
        read_exactly(connection, read_exactly(connection, 2)[1])
        connection.sendall(b"\x05\x02")
        token = read_exactly(connection, read_exactly(connection, 2)[1]).decode("ascii", "replace")
        read_exactly(connection, read_exactly(connection, 1)[0])
        connection.sendall(b"\x01\x00" if token == self.token else b"\x01\x01")
        command, target = self._request(connection)
        if token != self.token:
            return
        if command != CONNECT:
            if command == RESOLVE:
                self.names.append(target[0].lower())
            self._reply(connection, SOCKS_NOT_SUPPORTED)
            return
        self.targets.append(target)
        self.peers.append(connection.getpeername())
        try:
            page = socket.create_connection(("127.0.0.1", self._port_behind(*target)), timeout=10)
        except (KeyError, OSError):
            self._reply(connection, self.refusals.get(self._site_at(target[0]), SOCKS_REFUSED))
            return
        with page:
            page.settimeout(None)
            self._reply(connection, SOCKS_OK)
            threading.Thread(target=pump, args=(page, connection), daemon=True).start()
            pump(connection, page)

    def _port_behind(self, address: str, port: int) -> int:
        if address == "127.0.0.1":
            return port
        return self.sites[self._site_at(address)][port]

    def _site_at(self, address: str) -> str:
        return {own: name for name, own in self.addresses.items()}.get(address, "")

    @staticmethod
    def _request(connection: socket.socket) -> tuple[int, tuple[str, int]]:
        _version, command, _reserved, kind = read_exactly(connection, 4)
        if kind == 3:
            host = read_exactly(connection, read_exactly(connection, 1)[0]).decode("ascii", "replace")
        else:
            host = str(ipaddress.ip_address(read_exactly(connection, 4 if kind == 1 else 16)))
        return command, (host, struct.unpack("!H", read_exactly(connection, 2))[0])

    @staticmethod
    def _reply(connection: socket.socket, code: int) -> None:
        connection.sendall(bytes([5, code, 0, 1]) + bytes(6))
