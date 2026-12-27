"""The antivirus check: what it makes of Defender's words. Defender itself is asked on GitHub's computers only."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import virus_check  # noqa: E402

CLEAN = "Scan starting...\nScan finished.\nScanning C:\\x found no threats.\n"
ALARM = """Scan starting...
Scan finished.
Scanning C:\\x found 1 threats.

----------------------------- Threat information ------------------------------
Threat                  : Trojan:Win32/Wacatac.B!ml
Resources               : 1 total
-------------------------------------------------------------------------------
"""


def antivirus(alarms: tuple[str, ...] = (), sees: bool = True, fails: bool = False):
    """A Defender that names the files `alarms`, alone or in their folder, and the test file when it `sees`."""
    def ask(arguments: list[str]) -> str:
        if arguments[0] == "-SignatureUpdate":
            return "Signature update finished."
        if fails:
            return "CmdTool: Failed with hr = 0x800106ba."
        path = Path(arguments[arguments.index("-File") + 1])
        names = {file.name for file in [path, *path.rglob("*")]}
        return ALARM if names & {*alarms, *([virus_check.SAMPLE] if sees else [])} else CLEAN
    return ask


@pytest.fixture
def given(tmp_path: Path) -> list[Path]:
    """An installer and an engine as they are given to people."""
    engine = tmp_path / "engine"
    (engine / "locales" / "deep").mkdir(parents=True)
    for path in (tmp_path / "setup.exe", engine / "chrome.exe", engine / "chrome.dll", engine / "locales" / "de.pak"):
        path.write_bytes(b"MZ")
    return [tmp_path / "setup.exe", engine]


def test_clean_files_pass_and_nothing_is_left_behind(given: list[Path], capsys: pytest.CaptureFixture[str]):
    assert virus_check.check(given, antivirus()) == 0
    said = capsys.readouterr().out
    assert all(f"{name}: clean" in said for name in ("setup.exe", "chrome.exe", "chrome.dll", "engine"))
    assert not list(given[1].rglob(virus_check.SAMPLE))


def test_an_alarm_is_named_and_the_rest_is_still_looked_at(given: list[Path], capsys: pytest.CaptureFixture[str]):
    assert virus_check.check(given, antivirus(alarms=("chrome.dll",))) == 1
    said = capsys.readouterr().out
    assert "chrome.dll: Trojan:Win32/Wacatac.B!ml" in said and "chrome.exe: clean" in said


def test_an_antivirus_that_sees_nothing_proves_nothing(given: list[Path]):
    with pytest.raises(SystemExit, match="does not find the test file"):
        virus_check.check(given, antivirus(sees=False))


def test_a_scan_that_failed_is_not_a_clean_one(given: list[Path]):
    with pytest.raises(SystemExit, match="did not look at"):
        virus_check.check(given, antivirus(fails=True))


def test_a_path_that_is_not_there_is_an_error(tmp_path: Path):
    with pytest.raises(SystemExit, match="nothing to look at"):
        virus_check.check([tmp_path / "gone.exe"], antivirus())


def test_the_newest_defender_is_taken_by_number(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    for name in ("4.18.9000.1-0", "4.18.25010.11-0"):
        folder = tmp_path / "Microsoft/Windows Defender/Platform" / name
        folder.mkdir(parents=True)
        (folder / "MpCmdRun.exe").touch()
    monkeypatch.setenv("ProgramData", str(tmp_path))
    assert virus_check.defender().parent.name == "4.18.25010.11-0"
