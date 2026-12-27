"""What a process and its descendants use, from one snapshot of the system (Windows): no process is opened, so sampling
does not disturb what it measures and sees sandboxed processes too."""

from __future__ import annotations

import ctypes
import struct
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass, field

SYSTEM_PROCESS_INFORMATION = 5
TOO_SMALL = 0xC0000004
# Offsets in SYSTEM_PROCESS_INFORMATION of 64-bit Windows.
PRIVATE_WORKING_SET, CREATED, USER_TIME, KERNEL_TIME = 8, 32, 40, 48
NAME_LENGTH, NAME_POINTER, PROCESS_ID, PARENT_ID, HANDLES = 56, 64, 80, 88, 96
TICKS_PER_SECOND = 10_000_000


@dataclass(frozen=True)
class Process:
    id: int
    parent: int
    name: str
    private_bytes: int
    handles: int
    cpu_seconds: float
    created: int


@dataclass(frozen=True)
class Usage:
    """The sum over some processes."""
    processes: int = 0
    private_bytes: int = 0
    handles: int = 0
    cpu_seconds: float = 0.0

    @classmethod
    def of(cls, processes: list[Process]) -> "Usage":
        return cls(len(processes), sum(p.private_bytes for p in processes), sum(p.handles for p in processes),
                   sum(p.cpu_seconds for p in processes))


@dataclass
class Sample:
    """The service and the engine processes it started, apart."""
    service: Usage = field(default_factory=Usage)
    engine: Usage = field(default_factory=Usage)


def snapshot() -> list[Process]:
    if sys.platform != "win32":
        raise SystemExit("the bench reads process figures of Windows only")
    query = ctypes.WinDLL("ntdll").NtQuerySystemInformation
    size = ctypes.c_ulong(1 << 20)
    while True:
        buffer = ctypes.create_string_buffer(size.value)
        status = query(SYSTEM_PROCESS_INFORMATION, buffer, size, ctypes.byref(size)) & 0xFFFFFFFF
        if status == 0:
            return parse(buffer.raw, lambda address, length: ctypes.wstring_at(address, length // 2))
        if status != TOO_SMALL:
            raise OSError(f"NtQuerySystemInformation: {status:#x}")
        size.value += 1 << 16   # processes start meanwhile


def parse(data: bytes, text_at) -> list[Process]:
    def number(offset: int, kind: str = "<Q") -> int:
        return struct.unpack_from(kind, data, start + offset)[0]

    found, start = [], 0
    while True:
        length = number(NAME_LENGTH, "<H")
        found.append(Process(
            id=number(PROCESS_ID), parent=number(PARENT_ID),
            name=text_at(number(NAME_POINTER), length) if length else "", private_bytes=number(PRIVATE_WORKING_SET),
            handles=number(HANDLES, "<I"), cpu_seconds=(number(USER_TIME) + number(KERNEL_TIME)) / TICKS_PER_SECOND,
            created=number(CREATED)))
        step = number(0, "<I")
        if not step:
            return found
        start += step


def descendants(root: int, processes: list[Process]) -> list[Process]:
    """Every process started by `root` or below it. A parent's id may be a newer process's: a child is younger."""
    by_id = {process.id: process for process in processes}
    children: dict[int, list[Process]] = {}
    for process in processes:
        parent = by_id.get(process.parent)
        if parent and parent.id != process.id and parent.created <= process.created:
            children.setdefault(parent.id, []).append(process)
    found, waiting = [], [root]
    while waiting:
        below = children.get(waiting.pop(), [])
        found += below
        waiting += [process.id for process in below]
    return found


def outlasting(ended: list[Process], patience: float = 60, look: Callable[[], list[Process]] = snapshot,
               pause: float = 1) -> tuple[list[Process], float]:
    """Those of `ended` that are still there after `patience` seconds, and how long the last one took to go. Windows
    takes the graphics memory from a process before it lets it go, half a minute and more when the memory is full
    (2026-12-27: the processes had one thread left and no parent)."""
    begun, there = time.monotonic(), {(process.id, process.created) for process in ended}
    while True:
        left = [process for process in look() if (process.id, process.created) in there]
        seconds = time.monotonic() - begun
        if not left or seconds >= patience:
            return left, round(seconds, 1)
        time.sleep(pause)


def sample(service: int) -> Sample:
    """The figures of the service with this process id and of its engines."""
    processes = snapshot()
    own = [process for process in processes if process.id == service]
    return Sample(Usage.of(own), Usage.of(descendants(service, processes)))
