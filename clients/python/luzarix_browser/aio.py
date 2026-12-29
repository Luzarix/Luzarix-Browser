"""The asyncio client: connect (starting `lbd` when none runs), call methods by group, read events."""

from __future__ import annotations

import asyncio
import time
from typing import Any, Callable

from . import __version__
from ._methods import API_VERSION
from .connection import Connection, Event
from .endpoint import api_endpoint
from .errors import ConnectionClosed, ServiceUnavailable
from .groups import Group
from .launch import lbd_path, start_detached
from .transport import connect_within
from .types.calls_async_2 import AsyncApi

# A client waits this long for a service it started (docs/reference/api.md "Transport").
START_TIMEOUT = 10.0
DEFAULT_NAME = f"luzarix-browser-python/{__version__}"


class AsyncClient(AsyncApi):
    """A session with the service. Use `await AsyncClient.connect(...)`; groups are attributes
    (`client.profiles.list()`).

    `hello` holds the result of `session.hello`: the chosen version, the service, the methods it implements and the
    events it can send."""

    def __init__(self, connection: Connection, hello: dict):
        self._connection = connection
        self.hello = hello
        self._groups = Group(self._invoke)

    @classmethod
    async def connect(cls, client: str = DEFAULT_NAME, events: tuple[str, ...] | list[str] = (),
                      start_service: bool = True, endpoint: str | None = None, token: str | None = None
                      ) -> "AsyncClient":
        """Opens the session. `events` lists the events to receive (exact names or groups such as `page.*`)."""
        address = endpoint or api_endpoint()
        try:
            reader, writer = await connect_within(address, 0.2)
        except OSError:
            if not start_service:
                raise ServiceUnavailable(f"no service answers at {address}") from None
            start_detached(lbd_path())
            try:
                reader, writer = await connect_within(address, START_TIMEOUT)
            except OSError as problem:
                raise ServiceUnavailable(f"the service did not come up at {address}: {problem}") from None
        connection = Connection(reader, writer)
        connection.start()
        params: dict[str, Any] = {"client": client, "versions": [API_VERSION], "events": list(events)}
        if token:
            params["token"] = token
        try:
            hello = await connection.call("session.hello", params, timeout=START_TIMEOUT)
        except BaseException:
            await connection.close()
            raise
        return cls(connection, hello)

    def __getattr__(self, name: str):
        if name.startswith("_"):
            raise AttributeError(name)
        return getattr(self._groups, name)

    def __dir__(self):
        return sorted({*super().__dir__(), *dir(self._groups)})

    def _invoke(self, method: str, params: dict):
        return self._connection.call(method, params)

    async def call(self, method: str, params: dict | None = None, *, request_id: str | None = None,
                   timeout: float | None = None) -> Any:
        """Calls `method` by name (for a method a newer service offers than this library's table knows)."""
        return await self._connection.call(method, params, request_id=request_id, timeout=timeout)

    async def next_event(self, timeout: float | None = None) -> Event:
        """The next event; `ConnectionClosed` when the session ended, `asyncio.TimeoutError` after `timeout`."""
        event = await asyncio.wait_for(self._connection.events.get(), timeout)
        if event is None:
            self._connection.events.put_nowait(None)
            raise ConnectionClosed("the session ended")
        return event

    async def wait_event(self, name: str, where: Callable[[dict], bool] = lambda params: True,
                         timeout: float = 30.0) -> Event:
        """The first event called `name` whose params pass `where`; earlier events of other kinds are dropped."""
        deadline = time.monotonic() + timeout
        while True:
            left = deadline - time.monotonic()
            if left <= 0:
                raise asyncio.TimeoutError(f"no {name} event in {timeout} s")
            event = await self.next_event(left)
            if event.name == name and where(event.params):
                return event

    async def close(self) -> None:
        await self._connection.close()

    async def __aenter__(self) -> "AsyncClient":
        return self

    async def __aexit__(self, *_exc) -> None:
        await self.close()

