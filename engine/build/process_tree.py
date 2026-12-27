"""A program together with everything it starts, ended as one (Windows only).

Ending ninja alone leaves the compilers and the linker it started at work: the link of chrome.dll goes on for an hour,
holds its files open, and the state of the build cannot be packed (2026-12-26: five hours of a chain lost that way).
Windows keeps a program and its descendants in a job, which is ended at once and says when nobody is left.
"""

from __future__ import annotations

import ctypes
import subprocess
import time
from ctypes import wintypes

CREATE_SUSPENDED = 0x4
BASIC_ACCOUNTING = 1
EXTENDED_LIMITS = 9
KILL_ON_JOB_CLOSE = 0x2000
END_SECONDS = 300  # a linker gives back tens of gigabytes before it is gone
LOOK_SECONDS = 0.2


class _Accounting(ctypes.Structure):
    _fields_ = [("times", ctypes.c_longlong * 4), ("page_faults", wintypes.DWORD), ("total", wintypes.DWORD),
                ("active", wintypes.DWORD), ("terminated", wintypes.DWORD)]


class _Limits(ctypes.Structure):
    _fields_ = [("times", ctypes.c_longlong * 2), ("flags", wintypes.DWORD), ("working_set", ctypes.c_size_t * 2),
                ("active", wintypes.DWORD), ("affinity", ctypes.c_size_t), ("priority", wintypes.DWORD * 2),
                ("transfers", ctypes.c_ulonglong * 6), ("memory", ctypes.c_size_t * 4)]


def _kernel() -> ctypes.WinDLL:
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateJobObjectW.restype = wintypes.HANDLE
    kernel.CreateJobObjectW.argtypes = [ctypes.c_void_p, wintypes.LPCWSTR]
    kernel.AssignProcessToJobObject.argtypes = [wintypes.HANDLE, wintypes.HANDLE]
    kernel.TerminateJobObject.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel.SetInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD]
    kernel.QueryInformationJobObject.argtypes = [wintypes.HANDLE, ctypes.c_int, ctypes.c_void_p, wintypes.DWORD,
                                                 ctypes.c_void_p]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    return kernel


class ProcessTree:
    """`command` running with all its descendants in one job. As a context manager: nobody of them outlives the block,
    not even when this script itself is ended."""

    def __init__(self, command: list[str], **options) -> None:
        self._kernel = _kernel()
        self._job = self._check(self._kernel.CreateJobObjectW(None, None))
        limits = _Limits(flags=KILL_ON_JOB_CLOSE)
        self._check(self._kernel.SetInformationJobObject(self._job, EXTENDED_LIMITS, ctypes.byref(limits),
                                                         ctypes.sizeof(limits)))
        # Started suspended: it must be in the job before it starts anybody.
        self.process = subprocess.Popen(command, creationflags=CREATE_SUSPENDED, **options)
        handle = wintypes.HANDLE(int(self.process._handle))  # noqa: SLF001  (Popen has no other way to the handle)
        self._check(self._kernel.AssignProcessToJobObject(self._job, handle))
        ctypes.WinDLL("ntdll").NtResumeProcess(handle)

    def __enter__(self) -> ProcessTree:
        return self

    def __exit__(self, *_problem: object) -> None:
        self.end()
        self._kernel.CloseHandle(self._job)

    @staticmethod
    def _check(result: int) -> int:
        if not result:
            raise ctypes.WinError(ctypes.get_last_error())
        return result

    def running(self) -> int:
        """How many processes of the tree are running."""
        counts = _Accounting()
        self._check(self._kernel.QueryInformationJobObject(self._job, BASIC_ACCOUNTING, ctypes.byref(counts),
                                                           ctypes.sizeof(counts), None))
        return counts.active

    def wait(self, seconds: float | None) -> int:
        """The exit code of the program itself; `subprocess.TimeoutExpired` after `seconds`."""
        return self.process.wait(timeout=seconds)

    def end(self) -> None:
        """Ends the program and everything it started; returns when they are gone."""
        if self.running():
            self._check(self._kernel.TerminateJobObject(self._job, 1))
        deadline = time.monotonic() + END_SECONDS
        while self.running():
            if time.monotonic() > deadline:
                raise TimeoutError(f"{self.running()} processes are still running {END_SECONDS} s after their end")
            time.sleep(LOOK_SECONDS)
        self.process.wait()
