"""Where the service listens (docs/reference/api.md "Transport"): a named pipe per user on Windows, a socket in the data folder
on macOS; `LB_API_ENDPOINT` names another endpoint (tests, a second service for development)."""

from __future__ import annotations

import ctypes
import os
import sys
from ctypes import wintypes
from pathlib import Path

PRODUCT_FOLDER = "Luzarix Browser"
ENDPOINT_VARIABLE = "LB_API_ENDPOINT"
DATA_DIR_VARIABLE = "LB_DATA_DIR"
TOKEN_QUERY = 0x0008
TOKEN_USER = 1


def current_user_sid() -> str:
    """The string SID of the user this process runs as (Windows)."""
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
    kernel32.GetCurrentProcess.restype = wintypes.HANDLE
    advapi32.OpenProcessToken.argtypes = [wintypes.HANDLE, wintypes.DWORD, ctypes.POINTER(wintypes.HANDLE)]
    advapi32.GetTokenInformation.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD,
                                             ctypes.POINTER(wintypes.DWORD)]
    advapi32.ConvertSidToStringSidW.argtypes = [ctypes.c_void_p, ctypes.POINTER(wintypes.LPWSTR)]
    token = wintypes.HANDLE()
    if not advapi32.OpenProcessToken(kernel32.GetCurrentProcess(), TOKEN_QUERY, ctypes.byref(token)):
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        size = wintypes.DWORD()
        advapi32.GetTokenInformation(token, TOKEN_USER, None, 0, ctypes.byref(size))
        buffer = ctypes.create_string_buffer(size.value)
        if not advapi32.GetTokenInformation(token, TOKEN_USER, buffer, size, ctypes.byref(size)):
            raise ctypes.WinError(ctypes.get_last_error())
        # TOKEN_USER starts with the pointer to the user's SID.
        sid = ctypes.cast(buffer, ctypes.POINTER(ctypes.c_void_p))[0]
        text = wintypes.LPWSTR()
        if not advapi32.ConvertSidToStringSidW(sid, ctypes.byref(text)):
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            return text.value
        finally:
            kernel32.LocalFree(text)
    finally:
        kernel32.CloseHandle(token)


def data_dir() -> Path:
    """The service's data folder (`LB_DATA_DIR` moves it)."""
    explicit = os.environ.get(DATA_DIR_VARIABLE)
    if explicit:
        return Path(explicit)
    if sys.platform == "win32":
        return Path(os.environ["LOCALAPPDATA"]) / PRODUCT_FOLDER
    return Path.home() / "Library" / "Application Support" / PRODUCT_FOLDER


def api_endpoint() -> str:
    """The endpoint of the service API `lba/1` for the current user."""
    explicit = os.environ.get(ENDPOINT_VARIABLE)
    if explicit:
        return explicit
    if sys.platform == "win32":
        return rf"\\.\pipe\luzarix-browser-{current_user_sid()}"
    return str(data_dir() / "lbd.sock")
