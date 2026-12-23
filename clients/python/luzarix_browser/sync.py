"""The blocking client: the asyncio client on a background thread, the same groups as plain function calls."""

from __future__ import annotations

import asyncio
import threading
from concurrent.futures import TimeoutError as FutureTimeout
from typing import Any, Callable

from .aio import DEFAULT_NAME, AsyncClient
from .connection import Event
from .errors import ConnectionClosed, Timeout
from .groups import Group
from .types.calls_sync_2 import SyncApi


class Client(SyncApi):
    """A session with the service for programs without an event loop. Use `Client.connect(...)` (or `with`);
    groups are attributes: `client.profiles.start(profile="Shop")`. Thread-safe: calls may come from any thread."""

    def __init__(self, loop: asyncio.AbstractEventLoop, thread: threading.Thread, inner: AsyncClient):
        self._loop, self._thread, self._inner = loop, thread, inner
        self.hello = inner.hello
        self._groups = Group(self._invoke)

    @classmethod
    def connect(cls, client: str = DEFAULT_NAME, events: tuple[str, ...] | list[str] = (),
                start_service: bool = True, endpoint: str | None = None, token: str | None = None) -> "Client":
        loop = asyncio.new_event_loop()
        thread = threading.Thread(target=loop.run_forever, name="luzarix-browser-client", daemon=True)
        thread.start()
        future = asyncio.run_coroutine_threadsafe(
            AsyncClient.connect(client, events, start_service, endpoint, token), loop)
        try:
            inner = future.result()
        except BaseException:
            loop.call_soon_threadsafe(loop.stop)
            thread.join()
            raise
        return cls(loop, thread, inner)

    def __getattr__(self, name: str):
        if name.startswith("_"):
            raise AttributeError(name)
        return getattr(self._groups, name)

    def __dir__(self):
        return sorted({*super().__dir__(), *dir(self._groups)})

    def _run(self, coroutine, timeout: float | None = None):
        if self._loop.is_closed():
            coroutine.close()
            raise ConnectionClosed("the client is closed")
        future = asyncio.run_coroutine_threadsafe(coroutine, self._loop)
        try:
            return future.result(None if timeout is None else timeout + 5)
        except FutureTimeout:
            future.cancel()
            raise Timeout(-32006, "the service did not answer in time", True) from None

    def _invoke(self, method: str, params: dict):
        return self._run(self._inner.call(method, params))

    def call(self, method: str, params: dict | None = None, *, request_id: str | None = None,
             timeout: float | None = None) -> Any:
        """Calls `method` by name; `timeout` (seconds) ends the wait with `asyncio.TimeoutError`."""
        return self._run(self._inner.call(method, params, request_id=request_id, timeout=timeout), timeout)

    def next_event(self, timeout: float | None = None) -> Event:
        """The next event; `ConnectionClosed` when the session ended, `asyncio.TimeoutError` after `timeout`."""
        return self._run(self._inner.next_event(timeout), timeout)

    def wait_event(self, name: str, where: Callable[[dict], bool] = lambda params: True,
                   timeout: float = 30.0) -> Event:
        """The first event called `name` whose params pass `where`."""
        return self._run(self._inner.wait_event(name, where, timeout), timeout)

    def close(self) -> None:
        if self._loop.is_closed():
            return
        self._run(self._inner.close())
        self._loop.call_soon_threadsafe(self._loop.stop)
        self._thread.join(timeout=5)
        self._loop.close()

    def __enter__(self) -> "Client":
        return self

    def __exit__(self, *_exc) -> None:
        self.close()
