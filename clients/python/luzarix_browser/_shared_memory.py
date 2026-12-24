"""Named shared memory of Windows: a ring is read, and its consumer entries are written."""

from __future__ import annotations

import ctypes
from ctypes import wintypes

# Read and write: a reader puts its process id into the ring's consumer entries.
FILE_MAP_ACCESS = 0x0004 | 0x0002

_kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
_kernel32.OpenFileMappingW.restype = wintypes.HANDLE
_kernel32.OpenFileMappingW.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.LPCWSTR)
_kernel32.MapViewOfFile.restype = ctypes.c_void_p
_kernel32.MapViewOfFile.argtypes = (wintypes.HANDLE, wintypes.DWORD, wintypes.DWORD, wintypes.DWORD, ctypes.c_size_t)
_kernel32.UnmapViewOfFile.argtypes = (ctypes.c_void_p,)
_kernel32.CloseHandle.argtypes = (wintypes.HANDLE,)
_kernel32.VirtualQuery.restype = ctypes.c_size_t
_kernel32.VirtualQuery.argtypes = (ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t)


class _Region(ctypes.Structure):
    _fields_ = [("BaseAddress", ctypes.c_void_p), ("AllocationBase", ctypes.c_void_p),
                ("AllocationProtect", wintypes.DWORD), ("PartitionId", wintypes.WORD), ("RegionSize", ctypes.c_size_t),
                ("State", wintypes.DWORD), ("Protect", wintypes.DWORD), ("Type", wintypes.DWORD)]


class SharedMemory:
    """A view of the section `name`; aligned numbers are read in one piece."""

    slot_count = 0
    slot_size = 0

    def __init__(self, name: str):
        section = _kernel32.OpenFileMappingW(FILE_MAP_ACCESS, False, name)
        if not section:
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            self._base = _kernel32.MapViewOfFile(section, FILE_MAP_ACCESS, 0, 0, 0)
            if not self._base:
                raise ctypes.WinError(ctypes.get_last_error())
        finally:
            _kernel32.CloseHandle(section)
        region = _Region()
        _kernel32.VirtualQuery(self._base, ctypes.byref(region), ctypes.sizeof(region))
        self.size = region.RegionSize

    def u32(self, offset: int) -> int:
        return ctypes.c_uint32.from_address(self._base + offset).value

    def u64(self, offset: int) -> int:
        return ctypes.c_uint64.from_address(self._base + offset).value

    def set_u64(self, offset: int, value: int) -> None:
        ctypes.c_uint64.from_address(self._base + offset).value = value

    def rect(self, offset: int) -> tuple[int, int, int, int]:
        return tuple((ctypes.c_uint32 * 4).from_address(self._base + offset))

    def read(self, offset: int, length: int) -> bytes:
        return ctypes.string_at(self._base + offset, length)

    def close(self) -> None:
        """Afterwards nothing may be read."""
        if self._base:
            _kernel32.UnmapViewOfFile(self._base)
            self._base = None
