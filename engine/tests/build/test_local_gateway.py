"""`local_gateway.py`: the DNS answers and the SOCKS5 way to a page, spoken as the engine speaks them."""

import socket
import struct

from engine_session import Pages
from local_gateway import LocalRoute, read_exactly


def query(name: str, kind: int = 1) -> bytes:
    labels = b"".join(bytes([len(part)]) + part.encode() for part in name.split("."))
    return b"\x12\x34\x01\x00\x00\x01" + bytes(6) + labels + struct.pack("!BHH", 0, kind, 1)


def asked(route: LocalRoute, message: bytes) -> bytes:
    host, port = route.host_env()["LUZARIX_GATEWAY_DNS"].split(":")
    with socket.create_connection((host, int(port)), timeout=5) as connection:
        connection.sendall(struct.pack("!H", len(message)) + message)
        size = struct.unpack("!H", connection.recv(2))[0]
        return connection.recv(size)


def connected(route: LocalRoute, address: str, port: int, token: str | None = None) -> tuple[socket.socket, int]:
    """A connection through the gateway and its SOCKS5 answer."""
    host, own = route.address.split(":")
    connection = socket.create_connection((host, int(own)), timeout=5)
    name = (token or route.token).encode()
    connection.sendall(b"\x05\x01\x02")
    assert connection.recv(2) == b"\x05\x02"
    connection.sendall(b"\x01" + bytes([len(name)]) + name + b"\x00")
    if connection.recv(2) != b"\x01\x00":
        return connection, -1
    connection.sendall(b"\x05\x01\x00\x01" + socket.inet_aton(address) + struct.pack("!H", port))
    return connection, connection.recv(10)[1]


def test_only_the_sites_exist_and_every_name_is_written_down():
    route = LocalRoute({"shop.test": {}, "frame.test": {}})
    try:
        assert asked(route, query("shop.test")).endswith(socket.inet_aton("127.1.0.1"))
        assert asked(route, query("FRAME.test")).endswith(socket.inet_aton("127.1.0.2"))
        assert struct.unpack("!H", asked(route, query("shop.test", 65))[6:8]) == (0,), "no other records"
        assert asked(route, query("update.example.com"))[3] & 15 == 3, "no such name"
        assert route.names == ["shop.test", "frame.test", "shop.test", "update.example.com"]
    finally:
        route.close()


def test_a_name_asked_of_the_way_out_is_written_down_and_refused():
    route = LocalRoute({})
    try:
        host, own = route.address.split(":")
        with socket.create_connection((host, int(own)), timeout=5) as connection:
            name = route.token.encode()
            connection.sendall(b"\x05\x01\x02\x01" + bytes([len(name)]) + name + b"\x00")
            assert read_exactly(connection, 4) == b"\x05\x02\x01\x00"
            connection.sendall(b"\x05\xf0\x00\x03\x04wpad" + bytes(2))
            assert connection.recv(10)[1] == 7
        assert route.names == ["wpad"]
    finally:
        route.close()


def test_a_site_answers_on_its_ports_and_nothing_else_is_reached():
    pages = Pages({"/": b"hello"})
    route = LocalRoute({"shop.test": {443: pages.server.server_port}})
    try:
        page, answer = connected(route, "127.1.0.1", 443)
        assert answer == 0
        page.sendall(b"GET / HTTP/1.0\r\n\r\n")
        assert page.recv(100).startswith(b"HTTP/1.0 200")
        assert connected(route, "127.1.0.1", 80)[1] == 5
        assert connected(route, "192.0.2.7", 443)[1] == 5
        assert connected(route, "127.1.0.1", 443, "another token")[1] == -1
        assert route.targets == [("127.1.0.1", 443), ("127.1.0.1", 80), ("192.0.2.7", 443)]
    finally:
        route.close()
        pages.close()
