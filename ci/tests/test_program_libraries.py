"""What a Windows program needs to start, read from its import tables."""

from __future__ import annotations

import struct
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import program_libraries  # noqa: E402

BEGINS, STORED, SIZE = 0x1000, 0x400, 0x400


def program(imported: list[str], delayed: list[str] | None = None) -> bytes:
    """A 64-bit executable of one section that holds nothing but its import tables."""
    delayed = delayed or []
    names = b"".join(name.encode() + b"\0" for name in imported + delayed)
    at = [BEGINS + sum(len(name) + 1 for name in (imported + delayed)[:number])
          for number in range(len(imported + delayed))]
    ordinary = b"".join(struct.pack("<5I", 0, 0, 0, name, 0) for name in at[:len(imported)]) + bytes(20)
    late = b"".join(struct.pack("<8I", 1, name, 0, 0, 0, 0, 0, 0) for name in at[len(imported):]) + bytes(32)
    directories = [(0, 0)] * 16
    directories[1] = (BEGINS + len(names), len(ordinary))
    directories[13] = (BEGINS + len(names) + len(ordinary), len(late))
    optional = bytes(112) + b"".join(struct.pack("<2I", *one) for one in directories)
    header = b"PE\0\0" + struct.pack("<2H3I2H", 0x8664, 1, 0, 0, 0, len(optional), 0)
    section = b".rdata\0\0" + struct.pack("<4I", SIZE, BEGINS, SIZE, STORED) + bytes(16)
    head = (bytes(0x3C) + struct.pack("<I", 0x40) + header + optional + section).ljust(STORED, b"\0")
    return head + (names + ordinary + late).ljust(SIZE, b"\0")


def test_the_libraries_of_the_start_are_read():
    assert program_libraries.libraries(program(["KERNEL32.dll", "ws2_32.dll"], ["d3d11.dll"])) == [
        "KERNEL32.dll", "ws2_32.dll"]
    assert program_libraries.libraries(program([])) == []


@pytest.mark.parametrize("name", ["VCRUNTIME140.dll", "vcruntime140_1.dll", "MSVCP140.dll", "ucrtbased.dll", "MFPlat.DLL",
                                  "mf.dll", "MFReadWrite.dll"])
def test_a_library_that_is_not_everywhere_ends_the_build(tmp_path: Path, name: str):
    (tmp_path / "one.exe").write_bytes(program(["KERNEL32.dll", name]))
    with pytest.raises(SystemExit, match=f"one.exe does not start on every Windows: it needs {name}"):
        program_libraries.check([tmp_path / "one.exe"])


def test_what_every_windows_has_is_fine(tmp_path: Path):
    imported = ["api-ms-win-crt-heap-l1-1-0.dll", "msvcrt.dll", "ucrtbase.dll"]
    (tmp_path / "one.exe").write_bytes(program(imported, ["mfplat.dll"]))
    program_libraries.check([tmp_path / "one.exe"])


def test_other_files_are_refused():
    with pytest.raises(ValueError, match="not a Windows program"):
        program_libraries.libraries(bytes(200))
