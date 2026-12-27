"""Ninja's time budget: when it is spent, nothing ninja started is left holding the files of the build."""

from __future__ import annotations

import os
import subprocess
import sys
import time

import pytest

import build

# A stand-in for ninja: starts a "linker" that holds a file open without sharing it for writing or deleting, then waits.
LINKER = "import sys, time; held = open(sys.argv[1], 'w'); held.write('x'); held.flush(); time.sleep(120)"
NINJA = ("import subprocess, sys, time; subprocess.Popen([sys.executable, '-c', sys.argv[1], sys.argv[2]]); "
         "time.sleep(float(sys.argv[3])); sys.exit(int(sys.argv[4]))")


def run(tmp_path, seconds, budget_minutes, code=0):
    command = [sys.executable, "-c", NINJA, LINKER, str(tmp_path / "held.obj"), str(seconds), str(code)]
    return build.run_with_budget(command, tmp_path, dict(os.environ), budget_minutes, tmp_path / "build.log")


def test_a_spent_budget_ends_the_linker_too_and_frees_its_files(tmp_path):
    for budget in (3, 20):  # a busy computer may need more than three seconds to start the stand-ins
        started = time.monotonic()
        assert run(tmp_path, seconds=120, budget_minutes=budget / 60) == 124
        assert time.monotonic() - started < 60
        if (tmp_path / "held.obj").exists():
            break
    assert (tmp_path / "held.obj").exists(), "the stand-in for the linker never ran"
    (tmp_path / "held.obj").unlink()   # Windows refuses this while a process holds the file
    (tmp_path / "build.log").unlink()  # the linker inherits the log as its output


def test_ninja_that_ends_in_time_gives_its_own_code(tmp_path):
    assert run(tmp_path, seconds=0, budget_minutes=1, code=3) == 3
    assert run(tmp_path, seconds=0, budget_minutes=None) == 0


def test_a_command_that_does_not_exist_is_an_error(tmp_path):
    with pytest.raises(OSError):
        build.run_with_budget([str(tmp_path / "ninja.exe")], tmp_path, dict(os.environ), 1, tmp_path / "build.log")
