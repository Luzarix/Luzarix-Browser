"""Where the processes of an engine stand when it leaves a question without an answer: a small dump of each (the stacks
of its threads, no page data), so that a check that failed on a hosted runner tells why. The names of the functions come
from the package's symbols.

A check writes them only when `LB_STALLS` names a folder; `engine_checks.py` gives every check its own.
"""

from __future__ import annotations

import ctypes
import os
import time
from ctypes import wintypes
from pathlib import Path

FOLDER = "LB_STALLS"
# PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_DUP_HANDLE; MiniDumpNormal | MiniDumpWithThreadInfo.
ACCESS, STACKS = 0x0400 | 0x0010 | 0x0040, 0x1000
# A process that is just loading its libraries cannot be read for a moment.
TRIES, PAUSE_S = 5, 0.3


def write(pid: int, file: Path) -> bool:
    """A dump of the process `pid` as `file`; False when it is gone or cannot be read."""
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    dbghelp = ctypes.WinDLL("dbghelp", use_last_error=True)
    kernel32.OpenProcess.restype = kernel32.CreateFileW.restype = wintypes.HANDLE
    dbghelp.MiniDumpWriteDump.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.HANDLE, ctypes.c_uint,
                                          ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
    process = kernel32.OpenProcess(ACCESS, False, pid)
    if not process:
        return False
    # msvcrt gives the handle of a file Python has opened.
    import msvcrt  # noqa: PLC0415 (Windows only)
    try:
        for attempt in range(TRIES):
            time.sleep(PAUSE_S if attempt else 0)
            with open(file, "wb") as out:
                target = msvcrt.get_osfhandle(out.fileno())
                if dbghelp.MiniDumpWriteDump(process, pid, target, STACKS, None, None, None):
                    return True
    finally:
        kernel32.CloseHandle(wintypes.HANDLE(process))
    return False


def save(processes: list[dict], question: str) -> list[Path]:
    """Dumps of `processes` (`engine_session.processes`) after `question` stayed without an answer: the browser's own is
    `browser-<pid>.dmp`, the others carry their type. Nothing without the folder, and once per folder."""
    folder = os.environ.get(FOLDER)
    if not folder or list(Path(folder).glob("*.dmp")):
        return []
    Path(folder).mkdir(parents=True, exist_ok=True)
    files = []
    for process in processes:
        _, _, rest = (process.get("CommandLine") or "").partition("--type=")
        kind = rest.split()[0] if rest else "browser"
        file = Path(folder) / f"{kind}-{process['ProcessId']}.dmp"
        if write(process["ProcessId"], file):
            files.append(file)
        else:
            file.unlink(missing_ok=True)
    print(f"{question} has no answer: {len(files)} dumps in {folder}", flush=True)
    return files
