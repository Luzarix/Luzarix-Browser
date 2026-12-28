"""A visible Chrome on the caller's desktop, used the way Windows uses it: mouse and key messages to its windows, the
window pressed becomes the active one. For references on a hidden desktop only: neither the real mouse nor the desktop
of the user takes part. Windows."""

from __future__ import annotations

import ctypes
import time
from ctypes import wintypes

from engine_session import Window, kernel32, top_level_windows, user32

WM_MOUSEACTIVATE, WM_KEYDOWN, WM_KEYUP = 0x21, 0x100, 0x101
WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP = 0x200, 0x201, 0x202, 0x204, 0x205
MA_NOACTIVATE, MA_NOACTIVATEANDEAT = 3, 4
HTCLIENT, SMTO_ABORTIFHUNG = 1, 2
VK_CONTROL = 0x11
GWL_EXSTYLE, WS_EX_TRANSPARENT = -20, 0x20
KEYS = {"Escape": 0x1B, "Enter": 0x0D, "ArrowDown": 0x28, "Tab": 0x09, "F11": 0x7A,
        **{f"Key{letter}": ord(letter) for letter in "ABCDEFGHIJKLMNOPQRSTUVWXYZ"}}


class GuiThreadInfo(ctypes.Structure):
    _fields_ = [("cbSize", wintypes.DWORD), ("flags", wintypes.DWORD), ("hwndActive", wintypes.HWND),
                ("hwndFocus", wintypes.HWND), ("hwndCapture", wintypes.HWND), ("hwndMenuOwner", wintypes.HWND),
                ("hwndMoveSize", wintypes.HWND), ("hwndCaret", wintypes.HWND), ("rcCaret", wintypes.RECT)]


user32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]
user32.SendMessageTimeoutW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM, wintypes.UINT,
                                       wintypes.UINT, ctypes.POINTER(ctypes.c_size_t)]
user32.GetWindowLongW.argtypes = [wintypes.HWND, ctypes.c_int]
user32.SetActiveWindow.argtypes = [wintypes.HWND]


class VisibleChrome:
    """The windows of one browser process; `page` is where the page's viewport begins on the screen."""

    def __init__(self, pids: set[int]):
        self.pids = pids
        self.main = max(self.windows(), key=lambda w: (w.rect[2] - w.rect[0]) * (w.rect[3] - w.rect[1]))
        self.thread = user32.GetWindowThreadProcessId(wintypes.HWND(self.main.hwnd), None)
        self.page = (0, 0)

    def windows(self) -> list[Window]:
        """The shown windows that take the pointer, the topmost first."""
        return [w for w in top_level_windows(self.pids) if w.on_screen and w.class_name.startswith("Chrome_WidgetWin")
                and not user32.GetWindowLongW(w.hwnd, GWL_EXSTYLE) & WS_EX_TRANSPARENT]

    def _threads(self) -> GuiThreadInfo:
        info = GuiThreadInfo(cbSize=ctypes.sizeof(GuiThreadInfo))
        user32.GetGUIThreadInfo(self.thread, ctypes.byref(info))
        return info

    def active(self) -> str:
        """Which window is the active one: the browser's, one in front of it, or none."""
        hwnd = self._threads().hwndActive
        return "none" if not hwnd else "browser" if hwnd == self.main.hwnd else "popup"

    def move_page(self, x: int, y: int) -> None:
        self.page = (x, y)

    def _under(self, x: int, y: int) -> int:
        if captured := self._threads().hwndCapture:
            return captured
        for window in self.windows():
            left, top, right, bottom = window.rect
            if left <= x < right and top <= y < bottom:
                return window.hwnd
        return self.main.hwnd

    def _activate(self, hwnd: int, message: int) -> None:
        """What Windows does before it delivers a press."""
        if hwnd == self._threads().hwndActive:
            return
        answer = ctypes.c_size_t()
        user32.SendMessageTimeoutW(hwnd, WM_MOUSEACTIVATE, self.main.hwnd, message << 16 | HTCLIENT, SMTO_ABORTIFHUNG,
                                   5000, ctypes.byref(answer))
        if answer.value in (MA_NOACTIVATE, MA_NOACTIVATEANDEAT):
            return
        own = kernel32.GetCurrentThreadId()
        user32.AttachThreadInput(own, self.thread, True)
        user32.SetActiveWindow(hwnd)
        user32.AttachThreadInput(own, self.thread, False)

    def click(self, at: tuple[int, int], button: str = "left") -> None:
        """At a point of the page."""
        down, up, held = {"left": (WM_LBUTTONDOWN, WM_LBUTTONUP, 1), "right": (WM_RBUTTONDOWN, WM_RBUTTONUP, 2)}[button]
        at_x, at_y = at[0] + self.page[0], at[1] + self.page[1]
        self._activate(self._under(at_x, at_y), down)
        for message, buttons in ((WM_MOUSEMOVE, 0), (down, held), (up, 0)):
            # The press may have closed the window it went to.
            hwnd = self._under(at_x, at_y)
            point = wintypes.POINT(at_x, at_y)
            user32.ScreenToClient(wintypes.HWND(hwnd), ctypes.byref(point))
            user32.PostMessageW(hwnd, message, buttons, (point.y & 0xFFFF) << 16 | point.x & 0xFFFF)
            time.sleep(0.05)

    def pass_over(self, at: tuple[int, int]) -> None:
        """The mouse on its way over a point of the page to somewhere else."""
        for step in range(5):
            point = wintypes.POINT(at[0] + self.page[0] + 12 * step, at[1] + self.page[1])
            user32.ScreenToClient(wintypes.HWND(self.main.hwnd), ctypes.byref(point))
            user32.PostMessageW(self.main.hwnd, WM_MOUSEMOVE, 0, (point.y & 0xFFFF) << 16 | point.x & 0xFFFF)
            time.sleep(0.03)

    def key(self, code: str) -> None:
        """To the window that has the keyboard."""
        threads = self._threads()
        hwnd = threads.hwndFocus or threads.hwndActive or self.main.hwnd
        scan = user32.MapVirtualKeyW(KEYS[code], 0) << 16 | 1
        user32.PostMessageW(hwnd, WM_KEYDOWN, KEYS[code], scan)
        time.sleep(0.03)
        user32.PostMessageW(hwnd, WM_KEYUP, KEYS[code], scan | 0xC0000000)

    def find(self) -> None:
        """Ctrl+F. That Ctrl is held is a state of the browser's thread, which messages alone do not change."""
        own = kernel32.GetCurrentThreadId()
        user32.AttachThreadInput(own, self.thread, True)
        try:
            self._hold(VK_CONTROL, True)
            self.key("KeyF")
            time.sleep(0.3)
            self._hold(VK_CONTROL, False)
        finally:
            user32.AttachThreadInput(own, self.thread, False)

    def _hold(self, key: int, down: bool) -> None:
        keys = (ctypes.c_ubyte * 256)()
        user32.GetKeyboardState(keys)
        keys[key] = 0x80 if down else 0
        user32.SetKeyboardState(keys)
