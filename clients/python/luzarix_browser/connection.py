"""One connection to the service: JSON-RPC 2.0 lines, requests matched by `id` (they may be pipelined and answered in any
order), events collected in a queue (docs/reference/api.md "Envelope")."""

from __future__ import annotations

import asyncio
import itertools
import json
from dataclasses import dataclass, field
from typing import Any

from .errors import ConnectionClosed, from_error_object

MAX_MESSAGE_BYTES = 4 << 20


@dataclass
class Event:
    """A notification of the service: `name` is the method (`profile.state`), `params` its payload."""

    name: str
    params: dict = field(default_factory=dict)


class Connection:
    """The asyncio side: `start()` once, then `call()` from any task; `close()` ends it."""

    def __init__(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter):
        self._reader, self._writer = reader, writer
        self._ids = itertools.count(1)
        self._pending: dict[int, asyncio.Future] = {}
        self._reading: asyncio.Task | None = None
        self._write_lock = asyncio.Lock()
        self.events: asyncio.Queue[Event | None] = asyncio.Queue()
        self.closed = False

    def start(self) -> None:
        self._reading = asyncio.get_running_loop().create_task(self._read_loop())

    async def call(self, method: str, params: dict | None = None, request_id: str | None = None,
                   timeout: float | None = None) -> Any:
        """Sends a request and returns its `result`; an error answer raises the exception of its kind."""
        if self.closed:
            raise ConnectionClosed("the connection is closed")
        number = next(self._ids)
        message: dict[str, Any] = {"jsonrpc": "2.0", "id": number, "method": method, "params": params or {}}
        if request_id:
            message["request_id"] = request_id
        data = json.dumps(message, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
        if len(data) > MAX_MESSAGE_BYTES:
            raise ValueError(f"the request is {len(data)} bytes; messages hold at most {MAX_MESSAGE_BYTES}")
        future = asyncio.get_running_loop().create_future()
        self._pending[number] = future
        try:
            async with self._write_lock:
                self._writer.write(data + b"\n")
                await self._writer.drain()
            return await asyncio.wait_for(future, timeout)
        finally:
            self._pending.pop(number, None)

    async def close(self) -> None:
        """Ends the connection; calls still waiting fail with `ConnectionClosed`."""
        self._shut(ConnectionClosed("the connection was closed"))
        self._writer.close()
        try:
            await self._writer.wait_closed()
        except (OSError, ConnectionError):
            pass
        if self._reading:
            await asyncio.gather(self._reading, return_exceptions=True)

    async def _read_loop(self) -> None:
        reason: Exception = ConnectionClosed("the service closed the connection")
        try:
            while line := await self._reader.readline():
                if line.strip():
                    self._deliver(json.loads(line))
        except (OSError, ConnectionError, ValueError) as problem:
            reason = ConnectionClosed(f"the connection failed: {problem}")
        finally:
            self._shut(reason)
            # A program that never calls `close()` after the service is gone leaves no open pipe behind.
            self._writer.close()

    def _deliver(self, message: dict) -> None:
        number = message.get("id")
        if number is None:
            self.events.put_nowait(Event(message.get("method", ""), message.get("params") or {}))
            return
        future = self._pending.get(number)
        if future is None or future.done():
            return
        if "error" in message:
            future.set_exception(from_error_object(message["error"]))
        else:
            future.set_result(message.get("result"))

    def _shut(self, reason: Exception) -> None:
        if self.closed:
            return
        self.closed = True
        for future in self._pending.values():
            if not future.done():
                future.set_exception(reason)
        self.events.put_nowait(None)
