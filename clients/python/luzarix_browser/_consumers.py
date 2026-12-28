"""A reader's consumer entry in a ring (docs/reference/frames.md, "Reader"): the writer signals the event of every entry after
each frame, so a reader sleeps until there is something to read.

Python has no atomic compare-exchange. Readers in Python take turns through a named mutex and take the entries from
the last one down, while the other readers take the first free one with a compare-exchange: the two meet only when all
eight entries are wanted at once."""

from __future__ import annotations

import ctypes
import os
from contextlib import contextmanager
from ctypes import wintypes

AT_CONSUMERS = 64
MAX_CONSUMERS = 8
ERROR_INVALID_PARAMETER = 87
SYNCHRONIZE = 0x00100000
PROCESS_QUERY_LIMITED_INFORMATION = 0x1000
WAIT_OBJECT_0 = 0
WAIT_TIMEOUT = 0x102

_kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
_kernel32.CreateEventW.restype = wintypes.HANDLE
_kernel32.CreateEventW.argtypes = (ctypes.c_void_p, wintypes.BOOL, wintypes.BOOL, wintypes.LPCWSTR)
_kernel32.CreateMutexW.restype = wintypes.HANDLE
_kernel32.CreateMutexW.argtypes = (ctypes.c_void_p, wintypes.BOOL, wintypes.LPCWSTR)
_kernel32.ReleaseMutex.argtypes = (wintypes.HANDLE,)
_kernel32.OpenProcess.restype = wintypes.HANDLE
_kernel32.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
_kernel32.WaitForSingleObject.restype = wintypes.DWORD
_kernel32.WaitForSingleObject.argtypes = (wintypes.HANDLE, wintypes.DWORD)
_kernel32.CloseHandle.argtypes = (wintypes.HANDLE,)


def _alive(pid: int) -> bool:
    handle = _kernel32.OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, False, pid)
    if not handle:
        # No such process; anything else (access denied) means it exists.
        return ctypes.get_last_error() != ERROR_INVALID_PARAMETER
    try:
        return _kernel32.WaitForSingleObject(handle, 0) == WAIT_TIMEOUT
    finally:
        _kernel32.CloseHandle(handle)


@contextmanager
def _turn(ring: str):
    mutex = _kernel32.CreateMutexW(None, False, f"{ring}-python")
    if not mutex:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        _kernel32.WaitForSingleObject(mutex, 1000)
        try:
            yield
        finally:
            _kernel32.ReleaseMutex(mutex)
    finally:
        _kernel32.CloseHandle(mutex)


class Registration:
    """A taken entry and its event."""

    def __init__(self, memory, ring: str, offset: int, event: int):
        self._memory, self._ring, self._offset, self._event = memory, ring, offset, event
        self._entry = os.getpid()

    @classmethod
    def take(cls, memory, ring: str) -> "Registration | None":
        """Takes a free entry, or one of a process that has ended; `None` when all are in use (poll then)."""
        with _turn(ring):
            for index in reversed(range(MAX_CONSUMERS)):
                offset = AT_CONSUMERS + index * 8
                seen = memory.u64(offset)
                if seen and _alive(seen & 0xFFFFFFFF):
                    continue
                event = _kernel32.CreateEventW(None, False, False, f"{ring}-c{index}")
                if not event:
                    raise ctypes.WinError(ctypes.get_last_error())
                memory.set_u64(offset, os.getpid())
                return cls(memory, ring, offset, event)
        return None

    def wait(self, seconds: float) -> bool:
        """Sleeps until the writer's next frame, `seconds` at most."""
        return _kernel32.WaitForSingleObject(self._event, max(0, round(seconds * 1000))) == WAIT_OBJECT_0

    def release(self) -> None:
        """Gives the entry back (only while it is still this one's)."""
        with _turn(self._ring):
            if self._memory.u64(self._offset) == self._entry:
                self._memory.set_u64(self._offset, 0)
        _kernel32.CloseHandle(self._event)
