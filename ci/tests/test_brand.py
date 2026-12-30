"""Which icons a build gets: whole ones of Luzarix, neutral ones, or none at all."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import brand  # noqa: E402

NEEDED = ("icon.ico", "win/logo.png")


@pytest.fixture
def folder(tmp_path: Path) -> Path:
    for name in NEEDED:
        path = tmp_path / "brand" / "manager" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(b"picture")
    return tmp_path / "brand"


def test_a_whole_folder_is_taken(folder: Path):
    assert brand.icons("manager", NEEDED, folder) == folder / "manager"


def test_without_the_folder_a_build_is_neutral(tmp_path: Path):
    assert brand.icons("manager", NEEDED, tmp_path / "brand") is None


def test_a_folder_that_is_not_whole_stops_the_build(folder: Path):
    with pytest.raises(SystemExit, match="brand/engine.*icon.ico is missing"):
        brand.icons("engine", NEEDED, folder)
    (folder / "manager" / "icon.ico").write_bytes(b"")
    with pytest.raises(SystemExit, match="icon.ico is missing or empty"):
        brand.icons("manager", NEEDED, folder)


def test_a_file_nobody_uses_stops_the_build(folder: Path):
    (folder / "manager" / "icon2.ico").write_bytes(b"picture")
    with pytest.raises(SystemExit, match="icon2.ico is not used"):
        brand.icons("manager", NEEDED, folder)
