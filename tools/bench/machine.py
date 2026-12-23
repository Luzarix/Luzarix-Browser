"""The computer's own state (Windows)."""

from __future__ import annotations

import ctypes


class MEMORYSTATUSEX(ctypes.Structure):
    _fields_ = [("dwLength", ctypes.c_ulong), ("dwMemoryLoad", ctypes.c_ulong), ("ullTotalPhys", ctypes.c_ulonglong),
                ("ullAvailPhys", ctypes.c_ulonglong), ("ullTotalPageFile", ctypes.c_ulonglong),
                ("ullAvailPageFile", ctypes.c_ulonglong), ("ullTotalVirtual", ctypes.c_ulonglong),
                ("ullAvailVirtual", ctypes.c_ulonglong), ("ullAvailExtendedVirtual", ctypes.c_ulonglong)]


UNIX_EPOCH = 116_444_736_000_000_000   # in the 100 ns steps of a FILETIME


def now_ms() -> float:
    """The clock a page's times come from. `time.time()` of Python on Windows moves in steps of up to 16 ms."""
    ticks = ctypes.c_ulonglong()
    ctypes.WinDLL("kernel32").GetSystemTimePreciseAsFileTime(ctypes.byref(ticks))
    return (ticks.value - UNIX_EPOCH) / 10_000


def free_memory_percent() -> int:
    status = MEMORYSTATUSEX(dwLength=ctypes.sizeof(MEMORYSTATUSEX))
    if not ctypes.WinDLL("kernel32").GlobalMemoryStatusEx(ctypes.byref(status)):
        raise ctypes.WinError()
    return 100 - status.dwMemoryLoad
