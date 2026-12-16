"""The env wrapper hands a dotenv file's variables to the command and to nothing else, and never prints them."""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

import pytest

SCRIPT = Path(__file__).resolve().parents[1] / "with-env.ps1"
SHELL = shutil.which("powershell") or shutil.which("pwsh")
pytestmark = pytest.mark.skipif(SHELL is None, reason="PowerShell is not available")


def run(env_file: Path, command: str) -> subprocess.CompletedProcess:
    return subprocess.run([SHELL, "-NoProfile", "-File", str(SCRIPT), "-EnvFile", str(env_file), "-Run", command],
                          capture_output=True, text=True, check=False)


def probe(expression: str) -> str:
    """A command line in PowerShell syntax: Python exits 0 when the expression holds, 3 when not. Its own `-c` option
    must reach it untouched."""
    return f"& '{sys.executable}' -c \"import os, sys; sys.exit(0 if {expression} else 3)\""


def test_quoted_and_exported_values_reach_the_command(tmp_path):
    env_file = tmp_path / "x.env"
    env_file.write_text('# comment\nSECRET_ONE="abc def"\nexport SECRET_TWO=xyz\n\nEMPTY=\n', encoding="utf-8")
    both = "os.environ['SECRET_ONE'] == 'abc def' and os.environ['SECRET_TWO'] == 'xyz'"
    assert run(env_file, probe(both)).returncode == 0
    assert run(env_file, probe("'EMPTY' not in os.environ")).returncode == 0


def test_the_exit_code_of_the_command_is_the_exit_code_of_the_wrapper(tmp_path):
    env_file = tmp_path / "x.env"
    env_file.write_text("SECRET_ONE=1\n", encoding="utf-8")
    assert run(env_file, probe("False")).returncode == 3


def test_values_are_never_printed(tmp_path):
    env_file = tmp_path / "x.env"
    env_file.write_text("SECRET_ONE=value-that-must-not-show\n", encoding="utf-8")
    done = run(env_file, probe("True"))
    assert "value-that-must-not-show" not in done.stdout + done.stderr


@pytest.mark.parametrize("content, message", [("", "holds no values yet"), ("GH_TOKEN=\n", "holds no values yet")])
def test_a_file_without_values_is_an_error(tmp_path, content, message):
    env_file = tmp_path / "x.env"
    env_file.write_text(content, encoding="utf-8")
    done = run(env_file, probe("True"))
    assert done.returncode != 0 and message in done.stderr


def test_a_missing_file_is_an_error(tmp_path):
    done = run(tmp_path / "absent.env", probe("True"))
    assert done.returncode != 0 and "no such file" in done.stderr
