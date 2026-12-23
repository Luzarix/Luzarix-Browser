"""Tells one program that the user's session ends, as Windows does at a sign-out or a restart; nothing else hears it."""

from __future__ import annotations

import ctypes
from ctypes import wintypes

WM_QUERYENDSESSION, WM_ENDSESSION = 0x0011, 0x0016
CLASS = "LuzarixBrowserSessionEnd"


def end_session(process: int) -> None:
    """Returns when the program has finished its work."""
    user = ctypes.WinDLL("user32")
    user.SendMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
    user.SendMessageW.restype = ctypes.c_ssize_t
    found: list[int] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def look(window: int, _: int) -> bool:
        owner, name = wintypes.DWORD(), ctypes.create_unicode_buffer(64)
        user.GetWindowThreadProcessId(wintypes.HWND(window), ctypes.byref(owner))
        user.GetClassNameW(wintypes.HWND(window), name, len(name))
        if owner.value == process and name.value == CLASS:
            found.append(window)
        return True

    user.EnumWindows(look, 0)
    if not found:
        raise RuntimeError(f"process {process} does not listen for the end of the session")
    if user.SendMessageW(found[0], WM_QUERYENDSESSION, 0, 0) != 1:
        raise RuntimeError("the program does not let the session end")
    user.SendMessageW(found[0], WM_ENDSESSION, 1, 0)
