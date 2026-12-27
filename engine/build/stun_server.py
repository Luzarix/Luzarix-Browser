"""A local STUN server (RFC 8489 Binding only) for the WebRTC leak test: it answers every Binding request with the
address the request came from (XOR-MAPPED-ADDRESS) and remembers those addresses, so a check can tell which process
sent them. The answer takes the time of a way through the internet: one that comes at once can overtake the name the
browser registers for the local address, and the candidates then come in an order no real server gives."""

from __future__ import annotations

import contextlib
import socket
import struct
import threading

MAGIC = 0x2112A442
BINDING_REQUEST = 0x0001
BINDING_SUCCESS = 0x0101
XOR_MAPPED_ADDRESS = 0x0020
ROUND_TRIP_SECONDS = 0.03


def binding_answer(request: bytes, source: tuple[str, int]) -> bytes | None:
    """The success answer to a Binding request from `source` (IPv4); None for anything else."""
    if len(request) < 20:
        return None
    kind, _length, magic = struct.unpack("!HHI", request[:8])
    if kind != BINDING_REQUEST or magic != MAGIC:
        return None
    transaction = request[8:20]
    address = struct.unpack("!I", socket.inet_aton(source[0]))[0] ^ MAGIC
    value = struct.pack("!BBHI", 0, 0x01, source[1] ^ (MAGIC >> 16), address)
    attribute = struct.pack("!HH", XOR_MAPPED_ADDRESS, len(value)) + value
    return struct.pack("!HHI", BINDING_SUCCESS, len(attribute), MAGIC) + transaction + attribute


class StunServer:
    """Serves on 127.0.0.1 until closed; `sources` lists every (address, port) that asked."""

    def __init__(self) -> None:
        self.socket = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
        self.socket.bind(("127.0.0.1", 0))
        self.port = self.socket.getsockname()[1]
        self.sources: list[tuple[str, int]] = []
        self._open = True
        threading.Thread(target=self._serve, daemon=True).start()

    def _serve(self) -> None:
        while self._open:
            try:
                request, source = self.socket.recvfrom(2048)
            except OSError:
                return
            answer = binding_answer(request, source)
            if answer is not None:
                self.sources.append(source)
                threading.Timer(ROUND_TRIP_SECONDS, self._send, (answer, source)).start()

    def _send(self, answer: bytes, source: tuple[str, int]) -> None:
        with contextlib.suppress(OSError):
            self.socket.sendto(answer, source)

    def close(self) -> None:
        self._open = False
        self.socket.close()
