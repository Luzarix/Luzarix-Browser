"""Reads the frames of a page from the ring that `frames.open` returns (`docs/reference/frames.md`), without a copy of the picture
through the API.

    delivery = browser.frames.open(profile="Shop", kind="ring", max_fps=30)
    with FrameRing(delivery["name"]) as ring:
        while frame := ring.read(timeout=5):
            show(frame.pixels, frame.width, frame.height, frame.stride)   # B, G, R, X
"""

from __future__ import annotations

import sys
import time
from dataclasses import dataclass
from typing import Any

HEADER_SIZE = 4096
MAGIC = 0x3152464C   # "LFR1"
MAJOR = 1
OPEN = 1
AT_VERSION, AT_SLOT_COUNT, AT_SLOT_SIZE, AT_STATE, AT_PUBLISHED, AT_LATEST = 4, 12, 16, 36, 40, 48
SLOTS, SLOT_SIZE = 128, 64
AT_SEQ, AT_FRAME, AT_TIME, AT_WIDTH, AT_HEIGHT, AT_STRIDE = 0, 8, 16, 24, 28, 32
META, META_SIZE = 512, 256
META_DPR, META_DAMAGE_COUNT, META_CONTENT, META_DAMAGE = 8, 12, 16, 32
MAX_DAMAGE = 8
# How often a ring is asked for a new frame when it has no free consumer entry.
POLL_SECONDS = 0.001
# The longest sleep on the writer's signal before the ring is looked at again.
WAKE_SECONDS = 0.05

Rect = tuple[int, int, int, int]


class NotARing(ValueError):
    """The shared memory holds no frame ring this library reads."""


@dataclass(frozen=True)
class Frame:
    """One picture of the page's window: 4 bytes a pixel (blue, green, red, unused), rows `stride` bytes apart."""

    number: int
    time_us: int
    """When it was taken, on the clock of `time.perf_counter_ns() // 1000`."""
    width: int
    height: int
    stride: int
    pixels: bytes
    """A copy of the picture (B, G, R, X), `stride * height` bytes; `memoryview(pixels)` slices it without copying."""
    dpr: float
    content: Rect
    """The page's viewport in the frame: x, y, width, height."""
    damage: tuple[Rect, ...]
    """What changed since the frame before; empty means all of it."""

    def array(self):
        """The pixels as a numpy array (height, width, 4); needs numpy."""
        import numpy  # noqa: PLC0415 (optional)

        rows = numpy.frombuffer(self.pixels, dtype=numpy.uint8).reshape(self.height, self.stride)
        return rows[:, :self.width * 4].reshape(self.height, self.width, 4)


class FrameRing:
    """The newest frame of a ring, by its name. A page that changes its size gets a new ring of the same name; `read`
    goes on with that one. Use one ring from one thread."""

    def __init__(self, name: str):
        self.name = name
        self._seen = 0
        # None between a closed ring and the one that follows.
        self._memory: Any = None
        self._registration: Any = None
        self._take(_open(name))

    def _take(self, memory) -> None:
        from ._consumers import Registration  # noqa: PLC0415 (Windows only)

        self._memory, self._seen = memory, 0
        self._registration = Registration.take(memory, self.name)

    def read(self, timeout: float | None = None) -> Frame | None:
        """The newest frame not read yet; waits for one up to `timeout` seconds. `None` when the time is over or the
        delivery ended."""
        end = None if timeout is None else time.monotonic() + timeout
        while True:
            if (self._memory is None or self._memory.u32(AT_STATE) != OPEN) and not self._reopen(end):
                return None
            frame = self._newest()
            if frame:
                self._seen = frame.number
                return frame
            left = WAKE_SECONDS if end is None else end - time.monotonic()
            if left <= 0:
                return None
            if self._registration:
                self._registration.wait(min(left, WAKE_SECONDS))
            else:
                time.sleep(POLL_SECONDS)

    def _reopen(self, end: float | None) -> bool:
        """Waits for the ring that follows a closed one: a moment when the size changed, never when the page is gone."""
        # The closed ring is let go first: the writer cannot make a larger one of this name while it is held.
        self.close()
        limit = min(end or float("inf"), time.monotonic() + 1)
        while True:
            try:
                memory = _open(self.name)
            except (OSError, NotARing):
                memory = None
            if memory is not None:
                if memory.u32(AT_STATE) == OPEN:
                    self._take(memory)
                    return True
                memory.close()
            if time.monotonic() >= limit:
                return False
            time.sleep(POLL_SECONDS)

    def _newest(self) -> Frame | None:
        memory = self._memory
        if memory.u64(AT_PUBLISHED) == 0:
            return None
        slot = memory.u32(AT_LATEST) % memory.slot_count
        at, meta = SLOTS + slot * SLOT_SIZE, META + slot * META_SIZE
        before = memory.u64(at + AT_SEQ)
        number, stride, height = memory.u64(at + AT_FRAME), memory.u32(at + AT_STRIDE), memory.u32(at + AT_HEIGHT)
        if before % 2 or number == self._seen or not 0 < stride * height <= memory.slot_size:
            return None
        pixels = memory.read(HEADER_SIZE + slot * memory.slot_size, stride * height)
        own = memory.u64(meta) == number
        damage = min(memory.u32(meta + META_DAMAGE_COUNT), MAX_DAMAGE) if own else 0
        frame = Frame(
            number=number, time_us=memory.u64(at + AT_TIME), width=memory.u32(at + AT_WIDTH), height=height,
            stride=stride, pixels=pixels, dpr=memory.u32(meta + META_DPR) / 1000 if own else 1.0,
            content=memory.rect(meta + META_CONTENT) if own else (0, 0, memory.u32(at + AT_WIDTH), height),
            damage=tuple(memory.rect(meta + META_DAMAGE + index * 16) for index in range(damage)))
        # A changed number: the writer was filling the slot meanwhile.
        return frame if memory.u64(at + AT_SEQ) == before else None

    def close(self) -> None:
        """Gives the consumer entry back and lets go of the shared memory; `frames.close` ends the delivery."""
        if self._registration:
            self._registration.release()
            self._registration = None
        if self._memory is not None:
            self._memory.close()
            self._memory = None

    def __enter__(self) -> "FrameRing":
        return self

    def __exit__(self, *_: object) -> None:
        self.close()


def _open(name: str):
    if sys.platform != "win32":
        raise NotImplementedError("frame rings are read on Windows only")
    from ._shared_memory import SharedMemory  # noqa: PLC0415 (Windows only)

    memory = SharedMemory(name)
    count, size = memory.u32(AT_SLOT_COUNT), memory.u64(AT_SLOT_SIZE)
    if memory.u32(0) != MAGIC or memory.u32(AT_VERSION) & 0xFFFF != MAJOR or not 2 <= count <= 4 \
            or HEADER_SIZE + count * size > memory.size:
        memory.close()
        raise NotARing(f"{name} is not a frame ring this library reads")
    memory.slot_count, memory.slot_size = count, size
    return memory
