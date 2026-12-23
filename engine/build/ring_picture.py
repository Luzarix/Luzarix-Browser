"""The newest picture of a frame ring (docs/frames.md), read from its shared memory as any program would. Windows."""

from __future__ import annotations

import mmap
import struct
import time

AT_PUBLISHED, AT_LATEST, AT_SLOTS, SLOT_ENTRY = 40, 48, 128, 64
AT_SLOT_SIZE, AT_SLOT_OFFSET = 16, 24


class RingPicture:
    """One complete frame: rows of BGRX pixels."""

    def __init__(self, width: int, height: int, stride: int, pixels: bytes):
        self.width, self.height, self.stride, self.pixels = width, height, stride, pixels

    def pixel(self, x: int, y: int) -> list[int]:
        """Red, green and blue at (x, y)."""
        at = y * self.stride + x * 4
        blue, green, red = self.pixels[at:at + 3]
        return [red, green, blue]


def newest(name: str, size_bytes: int, seconds: float = 5) -> RingPicture:
    """The newest frame of the ring `name`; waits for the first one."""
    end = time.monotonic() + seconds
    with mmap.mmap(-1, size_bytes, tagname=name, access=mmap.ACCESS_READ) as ring:
        while time.monotonic() < end:
            if picture := _read(ring):
                return picture
            time.sleep(0.02)
    raise TimeoutError(f"no frame in {seconds} s")


def _read(ring: mmap.mmap) -> RingPicture | None:
    """The newest frame; none yet, or one the writer was filling meanwhile: None."""
    if not struct.unpack_from("<Q", ring, AT_PUBLISHED)[0]:
        return None
    slot = struct.unpack_from("<I", ring, AT_LATEST)[0]
    entry = AT_SLOTS + slot * SLOT_ENTRY
    before, _, _, width, height, stride = struct.unpack_from("<QQQIII", ring, entry)
    size, offset = struct.unpack_from("<QQ", ring, AT_SLOT_SIZE)
    first = offset + slot * size
    pixels = ring[first:first + stride * height]
    after = struct.unpack_from("<Q", ring, entry)[0]
    return RingPicture(width, height, stride, pixels) if before == after and before % 2 == 0 and stride else None
