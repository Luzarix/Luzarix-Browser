"""A ring written by the test, laid out as docs/reference/frames.md says, for what the fake engine never does: damage
rectangles, a torn frame, a ring that is closed and followed by a larger one."""

from __future__ import annotations

import ctypes
import struct
import uuid
from ctypes import wintypes

from luzarix_browser._shared_memory import _kernel32

_kernel32.CreateFileMappingW.restype = wintypes.HANDLE
_kernel32.CreateFileMappingW.argtypes = (wintypes.HANDLE, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD,
                                         wintypes.DWORD, wintypes.LPCWSTR)
_kernel32.OpenEventW.restype = wintypes.HANDLE
_kernel32.OpenEventW.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.LPCWSTR)
_kernel32.SetEvent.argtypes = (wintypes.HANDLE,)

SLOTS = 3


def unused_name() -> str:
    return rf"Local\luzarix-browser-frames-test-{uuid.uuid4().hex}"


class Writer:
    def __init__(self, name: str, width: int, height: int):
        self.name, self.width, self.height = name, width, height
        self.slot_size = (width * 4 * height + 4095) // 4096 * 4096
        total = 4096 + SLOTS * self.slot_size
        self._section = _kernel32.CreateFileMappingW(wintypes.HANDLE(-1), None, 0x04, 0, total, name)
        self.existed = ctypes.get_last_error() == 183
        self._base = _kernel32.MapViewOfFile(self._section, 0x000F001F, 0, 0, 0)
        ctypes.memset(self._base, 0, 4096)
        self.put(0, "<IHHIIQQII", 0x3152464C, 1, 1, 4096, SLOTS, self.slot_size, 4096, 0, 1)

    def put(self, offset: int, layout: str, *values) -> None:
        data = struct.pack(layout, *values)
        ctypes.memmove(self._base + offset, data, len(data))

    def get(self, offset: int) -> int:
        return ctypes.c_uint64.from_address(self._base + offset).value

    def publish(self, value: int, damage=(), torn: bool = False) -> None:
        number = self.get(40) + 1
        slot = number % SLOTS
        at, meta = 128 + slot * 64, 512 + slot * 256
        ctypes.memset(self._base + 4096 + slot * self.slot_size, value, self.width * 4 * self.height)
        self.put(at, "<QQQIIII", number * 2 + torn, number, 1000 * number, self.width, self.height, self.width * 4,
                 0x34325258)
        self.put(meta, "<QIIIIII", number, 1500, len(damage), 0, 0, self.width, self.height)
        for index, rect in enumerate(damage):
            self.put(meta + 32 + index * 16, "<IIII", *rect)
        self.put(48, "<I", slot)
        self.put(40, "<Q", number)
        self.wake()

    def wake(self) -> None:
        for index in range(8):
            if self.get(64 + index * 8):
                event = _kernel32.OpenEventW(0x00100002, False, f"{self.name}-c{index}")
                if event:
                    _kernel32.SetEvent(event)
                    _kernel32.CloseHandle(event)

    def consumers(self) -> list[int]:
        return [self.get(64 + index * 8) for index in range(8)]

    def close(self) -> None:
        if self._base:
            self.put(36, "<I", 2)
            self.wake()
            _kernel32.UnmapViewOfFile(self._base)
            _kernel32.CloseHandle(self._section)
            self._base = None
