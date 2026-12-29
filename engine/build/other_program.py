"""A program beside the browser, as a person has it: a window that takes the activation and, on request, covers the
whole screen. It obeys one line at a time on its input: `beside <window>`, `cover <window>` (the browser's, which loses
the activation) and `away`; the answer says whether it got it. Windows.

Started by `attention_check.py`; the window appears on the caller's desktop."""

from __future__ import annotations

import ctypes
import queue
import subprocess
import sys
import threading
from ctypes import wintypes
from pathlib import Path

from engine_session import Window, top_level_windows, user32

NAME = "luzarix-check-other-program"
LOOK_MS = 10
HWND_TOPMOST, HWND_NOTOPMOST = -1, -2
SWP_NOSIZE, SWP_NOMOVE, SWP_NOACTIVATE = 0x1, 0x2, 0x10


class OtherProgram:
    def __init__(self) -> None:
        self.process = subprocess.Popen([sys.executable, str(Path(__file__).resolve())], stdin=subprocess.PIPE,
                                        stdout=subprocess.PIPE, text=True)

    def ask(self, word: str, browser: int = 0) -> str:
        self.process.stdin.write(f"{word} {browser}\n")
        self.process.stdin.flush()
        return self.process.stdout.readline().strip()

    def windows_over(self, browser: set[int]) -> list[Window]:
        """What the user sees of the browser over this program's window, or anywhere while that is not shown."""
        own = self.process.pid
        shown = [w for w in top_level_windows(browser | {own})
                 if w.on_screen and not user32.IsIconic(w.hwnd) and w.rect[2] > w.rect[0]]
        return shown[:next((at for at, window in enumerate(shown) if window.pid == own), len(shown))]

    def close(self) -> None:
        self.process.stdin.close()
        self.process.wait(10)


def _take_the_activation(window: int, browser: int) -> bool:
    """A hidden desktop has no window in front, and its programs do not lose the activation to each other by
    themselves: together with the browser's thread this one gets it from there."""
    user32, own = ctypes.windll.user32, ctypes.windll.kernel32.GetCurrentThreadId()
    thread = user32.GetWindowThreadProcessId(browser, None)
    user32.AttachThreadInput(own, thread, True)
    user32.SetForegroundWindow(window)
    user32.SetActiveWindow(window)
    taken = user32.GetActiveWindow() == window
    # On top as well: Windows puts a program without the foreground under the active window.
    for place in (HWND_TOPMOST, HWND_NOTOPMOST):
        user32.SetWindowPos(window, wintypes.HWND(place), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)
    user32.AttachThreadInput(own, thread, False)
    return taken


class OwnWindow:
    """Its window. The orders come from a thread of their own: Windows waits for a program that does not take its
    messages, and the browser with it."""

    def __init__(self) -> None:
        import tkinter  # noqa: PLC0415

        ctypes.windll.user32.SetProcessDPIAware()
        self.root = tkinter.Tk()
        self.root.title(NAME)
        self.root.withdraw()
        self.orders: queue.Queue[str] = queue.Queue()
        threading.Thread(target=self._read, daemon=True).start()
        self.root.after(LOOK_MS, self._look)

    def _read(self) -> None:
        for line in sys.stdin:
            self.orders.put(line)
        self.orders.put("")

    def _look(self) -> None:
        while not self.orders.empty():
            order = self.orders.get()
            if not order:
                self.root.destroy()
                return
            print(self.obey(*order.split()), flush=True)
        self.root.after(LOOK_MS, self._look)

    def obey(self, word: str, browser: str) -> str:
        if word == "away":
            self.root.withdraw()
            return "away"
        wide, high = self.root.winfo_screenwidth(), self.root.winfo_screenheight()
        self.root.state("normal")
        self.root.geometry(f"200x120+{wide - 260}+{high - 260}")
        # Not over the whole screen: that would be a popup, and Chrome takes no popup for something that covers it.
        self.root.state("zoomed" if word == "cover" else "normal")
        self.root.lift()
        self.root.update()
        window = ctypes.windll.user32.GetAncestor(self.root.winfo_id(), 2)
        taken = _take_the_activation(window, int(browser))
        place = f"{self.root.winfo_width()}x{self.root.winfo_height()}"
        return f"{word} {place} {'active' if taken else 'not active'}"


if __name__ == "__main__":
    OwnWindow().root.mainloop()
