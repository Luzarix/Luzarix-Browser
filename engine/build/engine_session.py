"""Runs a built engine for a check without the service: pages served from memory, the engine started on a profile
folder of its own (optionally on a hidden desktop, so even a visible window never reaches the user's screen), its
processes and top-level windows found by that folder, everything ended afterwards.

chrome.exe may hand over to a browser process it starts itself and exit at once, so a session waits for what the
page reports, not for the process.
"""

from __future__ import annotations

import ctypes
import json
import os
import shutil
import ssl
import subprocess
import threading
import time
from collections.abc import Callable
from ctypes import wintypes
from dataclasses import dataclass, field
from email.message import Message
from http.server import BaseHTTPRequestHandler
from pathlib import Path

import desktop_rights
from page_server import PageServer
from work_folder import work_folder

user32 = ctypes.WinDLL("user32", use_last_error=True)
kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
dwmapi = ctypes.WinDLL("dwmapi")

GENERIC_ALL = 0x10000000
DWMWA_CLOAKED = 14


CONTENT_TYPES = {".js": "text/javascript; charset=utf-8", ".json": "application/json", ".png": "image/png",
                 ".svg": "image/svg+xml", ".pdf": "application/pdf", ".txt": "text/plain; charset=utf-8"}


class Pages:
    """A loopback server: `pages[path]` for GET, every POST body (JSON) appended to `reports`.

    `headers[path]` adds response headers to a page; `tls` serves HTTPS. Each connection has its own thread: Chrome
    opens some ahead of need and leaves them idle. Every GET is logged in `requests` (path, host, headers); one of a
    path in `delays` is answered that many seconds later. A POST to a path in `answers` gets what the function there
    makes of its headers (status, headers, body) instead.
    """

    def __init__(self, pages: dict[str, bytes], headers: dict[str, dict[str, str]] | None = None,
                 tls: ssl.SSLContext | None = None):
        self.pages = pages
        self.scheme = "https" if tls else "http"
        self.headers = headers or {}
        self.reports: list = []
        self.requests: list[dict] = []
        self.delays: dict[str, float] = {}
        self.answers: dict[str, Callable[[Message], tuple[int, dict[str, str], bytes]]] = {}
        owner = self

        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                path = self.path.split("?")[0]
                owner.requests.append({"path": path, "host": self.headers.get("Host", ""),
                                       "headers": {k.lower(): v for k, v in self.headers.items()}})
                time.sleep(owner.delays.get(path, 0))
                body = owner.pages.get(path)
                self.send_response(200 if body is not None else 404)
                kind = CONTENT_TYPES.get(Path(path).suffix, "text/html; charset=utf-8")
                self.send_header("Content-Type", kind)
                for name, value in owner.headers.get(path, {}).items():
                    self.send_header(name, value)
                self.end_headers()
                self.wfile.write(body or b"")

            def do_POST(self):
                body = self.rfile.read(int(self.headers.get("Content-Length", 0)))
                status, headers, answer = 204, {}, b""
                if self.path in owner.answers:
                    status, headers, answer = owner.answers[self.path](self.headers)
                else:
                    owner.reports.append(json.loads(body))
                self.send_response(status)
                for name, value in headers.items():
                    self.send_header(name, value)
                self.end_headers()
                self.wfile.write(answer)

            def log_message(self, *args):
                pass

        self.server = PageServer(Handler)
        if tls:
            self.server.socket = tls.wrap_socket(self.server.socket, server_side=True, do_handshake_on_connect=False)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def url(self, path: str) -> str:
        return f"{self.scheme}://127.0.0.1:{self.server.server_port}{path}"

    def wait(self, count: int, seconds: float) -> bool:
        """Waits until `count` reports arrived; false after `seconds`."""
        end = time.monotonic() + seconds
        while len(self.reports) < count and time.monotonic() < end:
            time.sleep(0.1)
        return len(self.reports) >= count

    def close(self) -> None:
        self.server.shutdown()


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


def start_on_desktop(command: list[str], desktop: str) -> None:
    """Starts `command` on the desktop `desktop` of this window station (its children inherit it)."""
    info = STARTUPINFOW()
    info.cb = ctypes.sizeof(info)
    info.lpDesktop = desktop
    process = PROCESS_INFORMATION()
    line = ctypes.create_unicode_buffer(subprocess.list2cmdline(command))
    if not kernel32.CreateProcessW(None, line, None, None, False, 0, None, None, ctypes.byref(info),
                                   ctypes.byref(process)):
        raise OSError(ctypes.get_last_error(), "CreateProcessW failed")
    kernel32.CloseHandle(process.hThread)
    kernel32.CloseHandle(process.hProcess)


# Windows draws its keyboard layout indicator itself, in the process that has the input, on a desktop without a taskbar
# (the hidden one the checks run on).
SYSTEM_INDICATOR = ("UAC_InputIndicatorOverlayWnd", "UAC Input Indicator")


@dataclass
class Window:
    hwnd: int
    pid: int
    class_name: str
    visible: bool
    cloaked: bool
    rect: tuple[int, int, int, int]

    @property
    def on_screen(self) -> bool:
        """The desktop shows it, and it is the program's own: visible, not cloaked."""
        return self.visible and not self.cloaked and self.class_name not in SYSTEM_INDICATOR


def top_level_windows(pids: set[int]) -> list[Window]:
    """Top-level windows of `pids` on the caller's desktop."""
    found: list[Window] = []

    @ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _):
        pid = wintypes.DWORD()
        user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if pid.value in pids:
            name = ctypes.create_unicode_buffer(256)
            user32.GetClassNameW(hwnd, name, 256)
            cloaked = wintypes.DWORD()
            dwmapi.DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, ctypes.byref(cloaked), ctypes.sizeof(cloaked))
            rect = wintypes.RECT()
            user32.GetWindowRect(hwnd, ctypes.byref(rect))
            found.append(Window(hwnd, pid.value, name.value, bool(user32.IsWindowVisible(hwnd)),
                                bool(cloaked.value), (rect.left, rect.top, rect.right, rect.bottom)))
        return True

    user32.EnumWindows(visit, 0)
    return found


def processes(marker: str) -> list[dict]:
    """chrome.exe processes whose command line carries `marker`: pid and command line."""
    script = ("Get-CimInstance Win32_Process -Filter \"Name='chrome.exe'\" | Where-Object { $_.CommandLine -like '*"
              + marker + "*' } | Select-Object ProcessId, CommandLine | ConvertTo-Json -Compress")
    out = subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True, text=True).stdout
    found = json.loads(out) if out.strip() else []
    return found if isinstance(found, list) else [found]


def end_processes(marker: str) -> None:
    """Ends every chrome.exe whose command line carries `marker`."""
    script = ("Get-CimInstance Win32_Process -Filter \"Name='chrome.exe'\" | Where-Object { $_.CommandLine -like '*"
              + marker + "*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }")
    subprocess.run(["powershell", "-NoProfile", "-Command", script], check=False)


@dataclass
class Session:
    """One engine run on a fresh profile folder; `desktop` names a hidden desktop to run on (None: the caller's)."""

    exe: Path
    args: list[str]
    desktop: str | None = None
    profile: Path = field(default_factory=lambda: work_folder("lb-session-"))
    # Extra environment variables of the engine (the caller's environment plus these).
    env: dict[str, str] | None = None
    _desktop_handle: int = 0

    def start(self, url: str) -> None:
        command = [str(self.exe), "--no-first-run", "--no-default-browser-check",
                   f"--user-data-dir={self.profile}", *self.args, url]
        if self.desktop is None:
            environment = {**os.environ, **self.env} if self.env else None
            subprocess.Popen(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, env=environment)
            return
        user32.CreateDesktopW.restype = wintypes.HANDLE
        self._desktop_handle = user32.CreateDesktopW(self.desktop, None, None, 0, GENERIC_ALL, None)
        if not self._desktop_handle:
            raise OSError(ctypes.get_last_error(), "CreateDesktopW failed")
        desktop_rights.as_the_users(self._desktop_handle)
        start_on_desktop(command, f"WinSta0\\{self.desktop}")

    def pids(self) -> set[int]:
        return {p["ProcessId"] for p in processes(self.profile.name)}

    def stop(self, keep_profile: bool = False) -> None:
        end_processes(self.profile.name)
        if self._desktop_handle:
            time.sleep(0.5)
            user32.CloseDesktop(wintypes.HANDLE(self._desktop_handle))
            self._desktop_handle = 0
        if not keep_profile:
            shutil.rmtree(self.profile, ignore_errors=True)
