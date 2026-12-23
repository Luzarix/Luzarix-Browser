"""A minimal Chrome DevTools Protocol client over the standard library: one WebSocket (RFC 6455, text frames, client
side) and request / reply calls. It exists for the control run only; the engine is driven through the service API.
"""

from __future__ import annotations

import base64
import http.client
import json
import os
import socket
import struct
import time
from urllib.parse import urlparse

TEXT, CLOSE, PING, PONG = 0x1, 0x8, 0x9, 0xA
MAX_MESSAGE = 64 << 20


def encode_frame(payload: bytes, opcode: int = TEXT, key: bytes | None = None) -> bytes:
    """One final frame of a client; `key` is the 4-byte mask (random when omitted)."""
    key = key or os.urandom(4)
    size = len(payload)
    head = bytes([0x80 | opcode])
    if size < 126:
        head += bytes([0x80 | size])
    elif size < 1 << 16:
        head += bytes([0x80 | 126]) + struct.pack(">H", size)
    else:
        head += bytes([0x80 | 127]) + struct.pack(">Q", size)
    masked = bytes(byte ^ key[index % 4] for index, byte in enumerate(payload))
    return head + key + masked


def parse_frame(buffer: bytes) -> tuple[bool, int, bytes, int] | None:
    """The first frame in `buffer` as (final, opcode, payload, bytes used), or None while it is incomplete."""
    if len(buffer) < 2:
        return None
    final, opcode, masked, size = bool(buffer[0] & 0x80), buffer[0] & 0x0F, bool(buffer[1] & 0x80), buffer[1] & 0x7F
    at = 2
    if size == 126 and len(buffer) >= 4:
        size, at = struct.unpack(">H", buffer[2:4])[0], 4
    elif size == 127 and len(buffer) >= 10:
        size, at = struct.unpack(">Q", buffer[2:10])[0], 10
    elif size >= 126:
        return None
    if size > MAX_MESSAGE:
        raise ValueError("a WebSocket frame is too large")
    key = buffer[at:at + 4] if masked else b""
    at += 4 if masked else 0
    if len(buffer) < at + size:
        return None
    payload = buffer[at:at + size]
    if masked:
        payload = bytes(byte ^ key[index % 4] for index, byte in enumerate(payload))
    return final, opcode, payload, at + size


class WebSocket:
    def __init__(self, url: str, timeout: float = 120):
        parts = urlparse(url)
        self.sock = socket.create_connection((parts.hostname, parts.port), timeout)
        self.buffer = b""
        key = base64.b64encode(os.urandom(16)).decode()
        self.sock.sendall((f"GET {parts.path} HTTP/1.1\r\nHost: {parts.hostname}:{parts.port}\r\n"
                           f"Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n"
                           "Sec-WebSocket-Version: 13\r\n\r\n").encode())
        while b"\r\n\r\n" not in self.buffer:
            self.buffer += self.receive_some()
        head, self.buffer = self.buffer.split(b"\r\n\r\n", 1)
        if b" 101 " not in head.split(b"\r\n", 1)[0]:
            raise ConnectionError(f"WebSocket handshake refused: {head[:80]!r}")

    def receive_some(self) -> bytes:
        chunk = self.sock.recv(1 << 16)
        if not chunk:
            raise ConnectionError("the browser closed the connection")
        return chunk

    def send(self, text: str) -> None:
        self.sock.sendall(encode_frame(text.encode("utf-8")))

    def receive(self) -> str:
        """The next text message (fragments joined); pings are answered, a close raises."""
        message = b""
        while True:
            frame = parse_frame(self.buffer)
            if frame is None:
                self.buffer += self.receive_some()
                continue
            final, opcode, payload, used = frame
            self.buffer = self.buffer[used:]
            if opcode == PING:
                self.sock.sendall(encode_frame(payload, PONG))
            elif opcode == CLOSE:
                raise ConnectionError("the browser closed the connection")
            elif opcode != PONG:
                message += payload
                if final:
                    return message.decode("utf-8")

    def close(self) -> None:
        try:
            self.sock.sendall(encode_frame(b"", CLOSE))
        except OSError:
            pass
        self.sock.close()


class Devtools:
    """Calls of one page target: `call("Page.navigate", {...})` returns the reply's result."""

    def __init__(self, socket_url: str, timeout: float = 120):
        self.socket = WebSocket(socket_url, timeout)
        self.last_id = 0

    def call(self, method: str, params: dict | None = None) -> dict:
        self.last_id += 1
        self.socket.send(json.dumps({"id": self.last_id, "method": method, "params": params or {}}))
        while True:
            reply = json.loads(self.socket.receive())
            if reply.get("id") == self.last_id:
                if "error" in reply:
                    raise RuntimeError(f"{method}: {reply['error']}")
                return reply.get("result", {})

    def evaluate(self, expression: str):
        result = self.call("Runtime.evaluate", {"expression": expression, "returnByValue": True})
        return result.get("result", {}).get("value")

    def close(self) -> None:
        self.socket.close()


def page_target(port: int, timeout: float = 30) -> str:
    """The DevTools WebSocket address of the first page of the browser listening on 127.0.0.1:`port`."""
    end = time.monotonic() + timeout
    while True:
        try:
            connection = http.client.HTTPConnection("127.0.0.1", port, timeout=2)
            connection.request("GET", "/json")
            targets = json.loads(connection.getresponse().read())
            connection.close()
            for target in targets:
                if target.get("type") == "page":
                    return target["webSocketDebuggerUrl"]
        except (OSError, ValueError, http.client.HTTPException):
            pass
        if time.monotonic() > end:
            raise TimeoutError(f"no page target on port {port}")
        time.sleep(0.5)
