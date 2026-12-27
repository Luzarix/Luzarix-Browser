"""The folder of one run of a check goes with it."""

from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

import work_folder

SCRIPT = "import work_folder; f = work_folder.work_folder('lb-own-'); (f / 'Default').mkdir(); print(f)"


def made(**more: str) -> Path:
    """The folder a process of its own made; the process has ended."""
    paths = os.pathsep.join([str(Path(work_folder.__file__).parent), os.environ.get("PYTHONPATH", "")])
    ended = subprocess.run([sys.executable, "-c", SCRIPT], capture_output=True, text=True, check=True,
                           env={**os.environ, "PYTHONPATH": paths, **more})
    return Path(ended.stdout.strip())


def test_the_folder_goes_when_the_check_ends():
    assert made().name.startswith("lb-own-") and not made().exists()


def test_it_stays_for_who_wants_to_look_into_it():
    folder = made(LB_KEEP_FOLDERS="1")
    assert (folder / "Default").is_dir()
    assert work_folder.remove(folder) and not folder.exists()
