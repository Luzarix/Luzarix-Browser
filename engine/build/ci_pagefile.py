"""Adds a page file on the build disk of a hosted Windows runner, at once and without a restart (NtCreatePagingFile).

A hosted runner has 16 GB of memory; the peaks of a Chromium build go beyond it and took a runner down (run 49935938106:
"lost communication with the server"). With a page file on D: (220 GB free) a peak is paged out instead. The CI job
runs this as a best effort: the build goes on without it. Windows only; never run it on a developer's computer.

Usage: python engine/build/ci_pagefile.py [--path D:\\pagefile.sys] [--gib 32] [--report]
"""

from __future__ import annotations

import argparse
import ctypes
import sys

from common import log

GIB = 1024**3
SE_PRIVILEGE_ENABLED = 0x2
TOKEN_ADJUST_PRIVILEGES = 0x20
TOKEN_QUERY = 0x8


def nt_path(path: str) -> str:
    """The NT form of a DOS path (`D:\\pagefile.sys` → `\\??\\D:\\pagefile.sys`)."""
    return path if path.startswith("\\??\\") else "\\??\\" + path


def commit_limit_gib() -> tuple[float, float]:
    """Physical memory and the commit limit (memory plus page files), GiB."""
    from ctypes import wintypes  # noqa: PLC0415  (Windows only)

    class MemoryStatus(ctypes.Structure):
        _fields_ = [("length", wintypes.DWORD), ("load", wintypes.DWORD), ("total_phys", ctypes.c_ulonglong),
                    ("avail_phys", ctypes.c_ulonglong), ("total_page_file", ctypes.c_ulonglong),
                    ("avail_page_file", ctypes.c_ulonglong), ("total_virtual", ctypes.c_ulonglong),
                    ("avail_virtual", ctypes.c_ulonglong), ("avail_extended", ctypes.c_ulonglong)]

    status = MemoryStatus()
    status.length = ctypes.sizeof(MemoryStatus)
    if not ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status)):
        raise OSError(ctypes.get_last_error(), "GlobalMemoryStatusEx")
    return status.total_phys / GIB, status.total_page_file / GIB


def enable_privilege(name: str) -> None:
    """Enables a privilege the process token holds but has off (an administrator holds `SeCreatePagefilePrivilege`)."""
    from ctypes import wintypes  # noqa: PLC0415  (Windows only)

    class Luid(ctypes.Structure):
        _fields_ = [("low", wintypes.DWORD), ("high", wintypes.LONG)]

    class TokenPrivileges(ctypes.Structure):
        _fields_ = [("count", wintypes.DWORD), ("luid", Luid), ("attributes", wintypes.DWORD)]

    # Every signature is declared: without it ctypes passes the pseudo handle of the process (-1 as an unsigned
    # pointer) as a C int and fails (2026-12-17, run 49992604860: "int too long to convert").
    advapi = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.GetCurrentProcess.argtypes = []
    kernel.GetCurrentProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel.CloseHandle.restype = wintypes.BOOL
    advapi.OpenProcessToken.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.POINTER(wintypes.HANDLE)]
    advapi.OpenProcessToken.restype = wintypes.BOOL
    advapi.LookupPrivilegeValueW.argtypes = [wintypes.LPCWSTR, wintypes.LPCWSTR, ctypes.POINTER(Luid)]
    advapi.LookupPrivilegeValueW.restype = wintypes.BOOL
    advapi.AdjustTokenPrivileges.argtypes = [wintypes.HANDLE, wintypes.BOOL, ctypes.POINTER(TokenPrivileges),
                                             wintypes.DWORD, ctypes.c_void_p, ctypes.c_void_p]
    advapi.AdjustTokenPrivileges.restype = wintypes.BOOL
    token = wintypes.HANDLE()
    if not advapi.OpenProcessToken(kernel.GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                                   ctypes.byref(token)):
        raise OSError(ctypes.get_last_error(), "OpenProcessToken")
    try:
        privileges = TokenPrivileges(1, Luid(), SE_PRIVILEGE_ENABLED)
        if not advapi.LookupPrivilegeValueW(None, name, ctypes.byref(privileges.luid)):
            raise OSError(ctypes.get_last_error(), "LookupPrivilegeValueW")
        ctypes.set_last_error(0)
        done = advapi.AdjustTokenPrivileges(token, False, ctypes.byref(privileges), 0, None, None)
        error = ctypes.get_last_error()  # ERROR_NOT_ALL_ASSIGNED: the token does not hold it
        if not done or error:
            raise OSError(error, f"AdjustTokenPrivileges({name})")
    finally:
        kernel.CloseHandle(token)


def create_paging_file(path: str, size: int) -> None:
    """Creates (or grows) the page file `path` of `size` bytes, used at once."""
    from ctypes import wintypes  # noqa: PLC0415  (Windows only)

    class UnicodeString(ctypes.Structure):
        _fields_ = [("length", wintypes.USHORT), ("maximum", wintypes.USHORT), ("buffer", wintypes.LPWSTR)]

    name = nt_path(path)
    buffer = ctypes.create_unicode_buffer(name)
    text = UnicodeString(len(name) * 2, (len(name) + 1) * 2, ctypes.cast(buffer, wintypes.LPWSTR))
    minimum, maximum = ctypes.c_longlong(size), ctypes.c_longlong(size)
    ntdll = ctypes.WinDLL("ntdll")
    ntdll.NtCreatePagingFile.argtypes = [ctypes.POINTER(UnicodeString), ctypes.POINTER(ctypes.c_longlong),
                                         ctypes.POINTER(ctypes.c_longlong), wintypes.ULONG]
    ntdll.NtCreatePagingFile.restype = ctypes.c_long
    status = ntdll.NtCreatePagingFile(ctypes.byref(text), ctypes.byref(minimum), ctypes.byref(maximum), 0)
    if status != 0:
        raise OSError(f"NtCreatePagingFile({path}) failed: NTSTATUS 0x{status & 0xFFFFFFFF:08X}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--path", default="D:\\pagefile.sys")
    parser.add_argument("--gib", type=int, default=32)
    parser.add_argument("--report", action="store_true", help="only print the memory and the commit limit")
    args = parser.parse_args(argv)
    if sys.platform != "win32":
        log("not Windows: no page file")
        return 0
    memory, limit = commit_limit_gib()
    log(f"memory {memory:.1f} GiB, commit limit {limit:.1f} GiB")
    if args.report:
        return 0
    enable_privilege("SeCreatePagefilePrivilege")
    create_paging_file(args.path, args.gib * GIB)
    memory, limit = commit_limit_gib()
    log(f"page file {args.path} of {args.gib} GiB added: commit limit {limit:.1f} GiB")
    return 0


if __name__ == "__main__":
    sys.exit(main())
