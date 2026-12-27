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


def antivirus(answers: dict[str, str], sample: str = ALARM):
    """A Defender that says `sample` about the test file and `answers` about the files of these names."""
    def ask(arguments: list[str]) -> str:
        if arguments[0] == "-SignatureUpdate":
            return "Signature update finished."
        name = Path(arguments[arguments.index("-File") + 1]).name
        return sample if name == "sample.txt" else answers[name]
    return ask


@pytest.fixture
def files(tmp_path: Path) -> list[Path]:
    paths = [tmp_path / "setup.exe", tmp_path / "engine"]
    for path in paths:
        path.write_bytes(b"MZ")
    return paths


def test_clean_files_pass(files: list[Path]):
    assert virus_check.check(files, antivirus({"setup.exe": CLEAN, "engine": CLEAN})) == 0


def test_an_alarm_is_named_and_the_rest_is_still_looked_at(files: list[Path], capsys: pytest.CaptureFixture[str]):
    assert virus_check.check(files, antivirus({"setup.exe": ALARM, "engine": CLEAN})) == 1
    said = capsys.readouterr().out
    assert "setup.exe: Trojan:Win32/Wacatac.B!ml" in said and "engine: clean" in said


def test_an_antivirus_that_sees_nothing_proves_nothing(files: list[Path]):
    with pytest.raises(SystemExit, match="does not recognise the test file"):
        virus_check.check(files, antivirus({"setup.exe": CLEAN, "engine": CLEAN}, sample=CLEAN))


def test_a_scan_that_failed_is_not_a_clean_one(files: list[Path]):
    with pytest.raises(SystemExit, match="did not look at"):
        virus_check.check(files, antivirus({"setup.exe": "CmdTool: Failed with hr = 0x800106ba."}))


def test_a_path_that_is_not_there_is_an_error(tmp_path: Path):
    with pytest.raises(SystemExit, match="nothing to look at"):
        virus_check.check([tmp_path / "gone.exe"], antivirus({}))


def test_the_newest_defender_is_taken_by_number(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    for name in ("4.18.9000.1-0", "4.18.25010.11-0"):
        folder = tmp_path / "Microsoft/Windows Defender/Platform" / name
        folder.mkdir(parents=True)
        (folder / "MpCmdRun.exe").touch()
    monkeypatch.setenv("ProgramData", str(tmp_path))
    assert virus_check.defender().parent.name == "4.18.25010.11-0"
