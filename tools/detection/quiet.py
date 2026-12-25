"""Runs a command on a hidden desktop of this window station (Windows only), so nothing it or its children open
(browsers, consoles) reaches the screen or takes the focus. The children inherit the desktop; the command's output goes
to a log file; the exit code is the command's.

Usage: python tools/detection/quiet.py <log file> <command> [args...]
"""

from __future__ import annotations

import ctypes
import msvcrt
import subprocess
import sys
from ctypes import wintypes
from pathlib import Path

sys.path.append(str(Path(__file__).resolve().parents[2] / "engine" / "build"))
import desktop_rights  # noqa: E402

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
GENERIC_ALL = 0x10000000
CREATE_NO_WINDOW = 0x08000000
STARTF_USESTDHANDLES = 0x00000100
HANDLE_FLAG_INHERIT = 0x00000001
INFINITE = 0xFFFFFFFF
UOI_NAME = 2
DESKTOP = "lb-quiet-desktop"


class STARTUPINFOW(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("lpReserved", wintypes.LPWSTR), ("lpDesktop", wintypes.LPWSTR),
                ("lpTitle", wintypes.LPWSTR), ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD),
                ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD), ("dwXCountChars", wintypes.DWORD),
                ("dwYCountChars", wintypes.DWORD), ("dwFillAttribute", wintypes.DWORD),
                ("dwFlags", wintypes.DWORD), ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD),
                ("lpReserved2", ctypes.c_void_p), ("hStdInput", wintypes.HANDLE),
                ("hStdOutput", wintypes.HANDLE), ("hStdError", wintypes.HANDLE)]


class PROCESS_INFORMATION(ctypes.Structure):
    _fields_ = [("hProcess", wintypes.HANDLE), ("hThread", wintypes.HANDLE), ("dwProcessId", wintypes.DWORD),
                ("dwThreadId", wintypes.DWORD)]


def current_desktop_name() -> str:
    """The name of the desktop this thread runs on ("Default" is the one the user sees)."""
    user32.GetThreadDesktop.restype = wintypes.HANDLE
    kernel32.GetCurrentThreadId.restype = wintypes.DWORD
    desktop = user32.GetThreadDesktop(kernel32.GetCurrentThreadId())
    buffer = ctypes.create_unicode_buffer(256)
    needed = wintypes.DWORD()
    if not user32.GetUserObjectInformationW(desktop, UOI_NAME, buffer, ctypes.sizeof(buffer), ctypes.byref(needed)):
        raise OSError(ctypes.get_last_error(), "GetUserObjectInformationW failed")
    return buffer.value


def on_hidden_desktop() -> bool:
    """Whether this process runs on a desktop other than the user's visible one."""
    return sys.platform == "win32" and current_desktop_name().lower() != "default"


def run(log: str, command: list[str], desktop_name: str = DESKTOP) -> int:
    """Runs `command` on the hidden desktop `desktop_name`, output to `log`, and returns its exit code."""
    user32.CreateDesktopW.restype = wintypes.HANDLE
    desktop = user32.CreateDesktopW(desktop_name, None, None, 0, GENERIC_ALL, None)
    if not desktop:
        raise OSError(ctypes.get_last_error(), "CreateDesktopW failed")
    desktop_rights.as_the_users(desktop)
    with open(log, "wb") as out:
        handle = msvcrt.get_osfhandle(out.fileno())
        kernel32.SetHandleInformation(wintypes.HANDLE(handle), HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT)
        info = STARTUPINFOW()
        info.cb = ctypes.sizeof(info)
        info.lpDesktop = f"WinSta0\\{desktop_name}"
        info.dwFlags = STARTF_USESTDHANDLES
        info.hStdOutput = info.hStdError = wintypes.HANDLE(handle)
        process = PROCESS_INFORMATION()
        line = ctypes.create_unicode_buffer(subprocess.list2cmdline(command))
        if not kernel32.CreateProcessW(None, line, None, None, True, CREATE_NO_WINDOW, None, None, ctypes.byref(info),
                                       ctypes.byref(process)):
            raise OSError(ctypes.get_last_error(), "CreateProcessW failed")
        kernel32.WaitForSingleObject(process.hProcess, INFINITE)
        code = wintypes.DWORD()
        kernel32.GetExitCodeProcess(process.hProcess, ctypes.byref(code))
        kernel32.CloseHandle(process.hThread)
        kernel32.CloseHandle(process.hProcess)
    user32.CloseDesktop(wintypes.HANDLE(desktop))
    return code.value


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    sys.exit(run(sys.argv[1], sys.argv[2:]))
