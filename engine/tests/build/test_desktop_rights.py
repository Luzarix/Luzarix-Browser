"""A hidden desktop for checks has the rights of the user's own."""

from __future__ import annotations

import ctypes
import secrets
import sys
from ctypes import wintypes

import pytest

pytestmark = pytest.mark.skipif(sys.platform != "win32", reason="desktops are Windows' own")


def rights(desktop: int) -> str:
    """The access rules and the integrity label of a desktop, in Windows' own notation."""
    advapi32 = ctypes.WinDLL("advapi32")
    parts, whole, text = 0x4 | 0x10, ctypes.c_void_p(), wintypes.LPWSTR()
    assert advapi32.GetSecurityInfo(wintypes.HANDLE(desktop), 7, parts, None, None, None, None,
                                    ctypes.byref(whole)) == 0
    assert advapi32.ConvertSecurityDescriptorToStringSecurityDescriptorW(whole, 1, parts, ctypes.byref(text), None)
    return text.value


def test_a_hidden_desktop_has_the_rights_of_the_present_one():
    import desktop_rights

    user32, kernel32 = ctypes.WinDLL("user32"), ctypes.WinDLL("kernel32")
    user32.CreateDesktopW.restype = user32.GetThreadDesktop.restype = wintypes.HANDLE
    made = user32.CreateDesktopW(f"lb-test-{secrets.token_hex(4)}", None, None, 0, 0x10000000, None)
    try:
        desktop_rights.as_the_users(made)
        assert rights(made) == rights(user32.GetThreadDesktop(kernel32.GetCurrentThreadId()))
    finally:
        user32.CloseDesktop(wintypes.HANDLE(made))
