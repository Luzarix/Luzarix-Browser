"""Processes and windows of the program under trial (`program_try.py`)."""

from __future__ import annotations

import csv
import ctypes
import subprocess
from ctypes import wintypes

WM_CLOSE = 0x0010
WINDOW_CLASS = "Tauri Window"
MESSAGE_CLASS = "#32770"   # Windows' own class of dialogs


def processes(name: str) -> list[int]:
    """The ids of the running processes with this file name."""
    listed = subprocess.run(["tasklist", "/FO", "CSV", "/NH"], capture_output=True, text=True, check=True).stdout
    return [int(row[1]) for row in csv.reader(listed.splitlines()) if len(row) > 1 and row[0].lower() == name.lower()]


def windows(process: int, wanted: str = WINDOW_CLASS) -> list[int]:
    """The windows of the program that a process shows (not the hidden helpers of its event loop: closing those breaks
    it), or its messages."""
    user = ctypes.WinDLL("user32")
    found: list[int] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def look(window: int, _: int) -> bool:
        owner = wintypes.DWORD()
        user.GetWindowThreadProcessId(wintypes.HWND(window), ctypes.byref(owner))
        kind = ctypes.create_unicode_buffer(64)
        user.GetClassNameW(wintypes.HWND(window), kind, len(kind))
        if owner.value == process and kind.value == wanted:
            found.append(window)
        return True

    user.EnumWindows(look, 0)
    return found


def close(process: int) -> None:
    """Asks the program's windows to close, as their close button does."""
    user = ctypes.WinDLL("user32")
    for window in windows(process):
        user.PostMessageW(wintypes.HWND(window), WM_CLOSE, 0, 0)
