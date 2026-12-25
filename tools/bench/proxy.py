"""A SOCKS5 proxy that can go away and come back, for the failure checks."""

from __future__ import annotations

import socket
import struct
import threading
from contextlib import suppress


# The bench's site for a profile behind the proxy, an address kept for documentation (RFC 5737): the gateway asks no
# proxy for this computer.
FAR = "203.0.113.80"


def read(client: socket.socket, length: int) -> bytes:
    data = b""
    while len(data) < length:
        part = client.recv(length - len(data))
        if not part:
            raise ConnectionError("closed")
        data += part
    return data


def pipe(source: socket.socket, target: socket.socket) -> None:
    try:
        while data := source.recv(65536):
            target.sendall(data)
        target.shutdown(socket.SHUT_WR)
    except OSError:
        pass


class Proxy:
    """Listens on a port of its own; `down()` ends every connection and refuses new ones, `up()` serves again."""

    def __init__(self):
        self.port = 0
        self.ports: set[int] = set()   # those its connections to the sites came from
        self.open: list[socket.socket] = []
        self.gate = threading.Lock()   # a connection is either among the open ones when `down` comes, or refused
        self.up()

    def up(self) -> None:
        self.serving = True
        self.listener = socket.create_server(("127.0.0.1", self.port))
        self.port = self.listener.getsockname()[1]
        threading.Thread(target=self.accept, args=(self.listener,), daemon=True).start()

    def down(self) -> None:
        self.listener.close()
        with self.gate:
            self.serving = False
            ending, self.open = self.open, []
        for connection in ending:
            with suppress(OSError):   # the other side ended it already
                connection.shutdown(socket.SHUT_RDWR)
            connection.close()

    def keep(self, connection: socket.socket) -> bool:
        """From now on `down` ends the connection, whatever it is doing; False (and closed) when it came too late."""
        with self.gate:
            if self.serving:
                self.open.append(connection)
                return True
        connection.close()
        return False

    def accept(self, listener: socket.socket) -> None:
        while True:
            try:
                client, _ = listener.accept()
            except OSError:
                return
            if self.keep(client):
                threading.Thread(target=self.serve, args=(client,), daemon=True).start()

    def serve(self, client: socket.socket) -> None:
        try:
            read(client, read(client, 2)[1])
            client.sendall(b"\x05\x00")
            _, command, _, kind = read(client, 4)
            host = (socket.inet_ntoa(read(client, 4)) if kind == 1 else
                    socket.inet_ntop(socket.AF_INET6, read(client, 16)) if kind == 4 else
                    read(client, read(client, 1)[0]).decode())
            port = struct.unpack(">H", read(client, 2))[0]
            if command != 1:   # CONNECT only
                client.sendall(b"\x05\x07\x00\x01" + bytes(6))
                client.close()
                return
            target = socket.create_connection(("127.0.0.1" if host == FAR else host, port), 10)
            target.settimeout(None)
            if not self.keep(target):
                raise ConnectionError("down")
            self.ports.add(target.getsockname()[1])
            client.sendall(b"\x05\x00\x00\x01" + bytes(6))
        except OSError:
            client.close()
            return
        threading.Thread(target=pipe, args=(target, client), daemon=True).start()
        pipe(client, target)
