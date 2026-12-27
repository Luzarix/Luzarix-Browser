"""The dumps a check keeps when the engine leaves a question without an answer."""

from __future__ import annotations

import subprocess
import sys

import pytest
import stall_dump


@pytest.fixture
def sleeper():
    process = subprocess.Popen([sys.executable, "-c", "import time; print('up', flush=True); time.sleep(60)"],
                               stdout=subprocess.PIPE)
    process.stdout.readline()   # it runs: what is just starting cannot be read
    yield process
    process.kill()
    process.wait()


def test_nothing_is_written_without_a_folder(monkeypatch, sleeper):
    monkeypatch.delenv(stall_dump.FOLDER, raising=False)
    assert stall_dump.save([{"ProcessId": sleeper.pid, "CommandLine": "chrome.exe"}], "pages.list") == []


@pytest.mark.skipif(sys.platform != "win32", reason="dumps of Windows")
def test_the_processes_are_dumped_once_and_named_by_their_type(monkeypatch, tmp_path, sleeper):
    monkeypatch.setenv(stall_dump.FOLDER, str(tmp_path))
    asked = [{"ProcessId": sleeper.pid, "CommandLine": "chrome.exe --type=renderer --lang=en"},
             {"ProcessId": 0, "CommandLine": None}]
    files = stall_dump.save(asked, "tracer.snapshot")
    assert [file.name for file in files] == [f"renderer-{sleeper.pid}.dmp"]
    assert files[0].read_bytes()[:4] == b"MDMP"
    assert [file.name for file in tmp_path.iterdir()] == [files[0].name]
    assert stall_dump.save(asked, "tracer.snapshot") == []
