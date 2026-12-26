"""The rights of a hidden desktop a check runs a browser on (Windows only).

A desktop made with default rights shuts out the strictest sandboxes, Windows' media processes among them: a page then
waits three seconds for its first answer about video encoders (0.5 s on the user's desktop), and protected video is
missing, so a browser looks to pages like another one than it is.
"""

from __future__ import annotations

import ctypes
from ctypes import wintypes

SE_WINDOW_OBJECT = 7
DACL_SECURITY_INFORMATION = 0x4
LABEL_SECURITY_INFORMATION = 0x10


def as_the_users(desktop: int) -> None:
    """Gives the new desktop `desktop` (a handle) the rights of the one this process runs on."""
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    advapi32 = ctypes.WinDLL("advapi32", use_last_error=True)
    user32.GetThreadDesktop.restype = wintypes.HANDLE
    own = wintypes.HANDLE(user32.GetThreadDesktop(kernel32.GetCurrentThreadId()))
    parts = DACL_SECURITY_INFORMATION | LABEL_SECURITY_INFORMATION
    access, label, whole = ctypes.c_void_p(), ctypes.c_void_p(), ctypes.c_void_p()
    code = advapi32.GetSecurityInfo(own, SE_WINDOW_OBJECT, parts, None, None, ctypes.byref(access),
                                    ctypes.byref(label), ctypes.byref(whole))
    code = code or advapi32.SetSecurityInfo(wintypes.HANDLE(desktop), SE_WINDOW_OBJECT, parts, None, None, access,
                                            label)
    kernel32.LocalFree(whole)
    if code:
        raise OSError(code, "a hidden desktop did not get the rights of the user's")
