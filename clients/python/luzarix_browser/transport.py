"""Opening the service's endpoint as an asyncio stream: a named pipe through the Windows proactor loop, a Unix socket
elsewhere. Messages are JSON lines of at most 4 MiB (docs/reference/api.md)."""

from __future__ import annotations

import asyncio
import sys
import time

# 4 MiB of message plus its line end, with room for the stream's own bookkeeping.
LINE_LIMIT = (4 << 20) + (64 << 10)


async def open_stream(address: str) -> tuple[asyncio.StreamReader, asyncio.StreamWriter]:
    """Connects once; raises OSError when nothing listens."""
    loop = asyncio.get_running_loop()
    if sys.platform == "win32":
        reader = asyncio.StreamReader(limit=LINE_LIMIT, loop=loop)
        protocol = asyncio.StreamReaderProtocol(reader, loop=loop)
        transport, _ = await loop.create_pipe_connection(lambda: protocol, address)
        return reader, asyncio.StreamWriter(transport, protocol, reader, loop)
    return await asyncio.open_unix_connection(address, limit=LINE_LIMIT)


async def connect_within(address: str, seconds: float) -> tuple[asyncio.StreamReader, asyncio.StreamWriter]:
    """Connects, retrying every 100 ms until `seconds` pass; the last OSError is raised then."""
    deadline = time.monotonic() + seconds
    while True:
        try:
            return await open_stream(address)
        except OSError:
            if time.monotonic() >= deadline:
                raise
            await asyncio.sleep(0.1)
