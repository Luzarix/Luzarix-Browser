"""What the proxy guide needs from the network, on this computer only: a SOCKS5 proxy and a "what is my IP" service
that answers with a documentation address."""

from __future__ import annotations

import select
import socket
import socketserver
import threading

EXIT_IP = "192.0.2.10"


def _read(connection: socket.socket, count: int) -> bytes:
    data = b""
    while len(data) < count:
        part = connection.recv(count - len(data))
        if not part:
            raise ConnectionError("closed early")
        data += part
    return data


class IpService(socketserver.BaseRequestHandler):
    def handle(self):
        self.request.recv(4096)
        self.request.sendall(f"HTTP/1.1 200 OK\r\nContent-Length: {len(EXIT_IP)}\r\nConnection: close\r\n\r\n"
                             f"{EXIT_IP}".encode())


class Socks5(socketserver.BaseRequestHandler):
    """RFC 1928 / 1929, `CONNECT` to addresses of this computer only; any name and password are taken."""

    def handle(self):
        methods = _read(self.request, _read(self.request, 2)[1])
        if 2 in methods:
            self.request.sendall(b"\x05\x02")
            _read(self.request, _read(self.request, 2)[1])
            _read(self.request, _read(self.request, 1)[0])
            self.request.sendall(b"\x01\x00")
        else:
            self.request.sendall(b"\x05\x00")
        _, command, _, kind = _read(self.request, 4)
        host = {1: lambda: socket.inet_ntoa(_read(self.request, 4)),
                3: lambda: _read(self.request, _read(self.request, 1)[0]).decode(),
                4: lambda: socket.inet_ntop(socket.AF_INET6, _read(self.request, 16))}[kind]()
        port = int.from_bytes(_read(self.request, 2), "big")
        if command != 1 or host != "127.0.0.1":
            self.request.sendall(b"\x05\x07\x00\x01" + bytes(6))
            return
        with socket.create_connection((host, port), timeout=10) as target:
            self.request.sendall(b"\x05\x00\x00\x01" + bytes(6))
            self._relay(target)

    def _relay(self, target: socket.socket):
        other = {self.request: target, target: self.request}
        while True:
            for ready in select.select(list(other), [], [], 10)[0] or [None]:
                data = ready.recv(65536) if ready else b""
                if not data:
                    return
                other[ready].sendall(data)


def serve(handler) -> socketserver.ThreadingTCPServer:
    """A server of `handler` on a free port of 127.0.0.1, serving on its own threads until `shutdown`."""
    server = socketserver.ThreadingTCPServer(("127.0.0.1", 0), handler)
    server.daemon_threads = True
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server
