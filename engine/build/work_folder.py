"""A folder for one run of a check: a profile, a host's files. It goes when the check ends. Set `LB_KEEP_FOLDERS` to look
into it afterwards.
"""

from __future__ import annotations

import atexit
import os
import shutil
import tempfile
import time
from pathlib import Path

KEEP = "LB_KEEP_FOLDERS"
TRIES, PAUSE_S = 10, 0.3   # a process that was just ended may hold its files for a moment


def remove(folder: Path) -> bool:
    for attempt in range(TRIES):
        time.sleep(PAUSE_S if attempt else 0)
        shutil.rmtree(folder, ignore_errors=True)
        if not folder.exists():
            return True
    return False


def work_folder(prefix: str = "lb-") -> Path:
    folder = Path(tempfile.mkdtemp(prefix=prefix))
    if not os.environ.get(KEEP):
        atexit.register(remove, folder)
    return folder
