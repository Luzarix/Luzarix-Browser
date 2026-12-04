"""Shared fixtures of the build script tests: the scripts' folder on the import path, GNU patch, a fake tree."""

from __future__ import annotations

import shutil
import sys
from pathlib import Path

import pytest

BUILD = Path(__file__).resolve().parents[2] / "build"
sys.path.insert(0, str(BUILD))

GIT_PATCH = Path(r"C:\Program Files\Git\usr\bin\patch.exe")


@pytest.fixture
def patch_bin() -> str:
    found = shutil.which("patch") or (str(GIT_PATCH) if GIT_PATCH.exists() else None)
    if not found:
        pytest.skip("GNU patch is not available")
    return found


def diff(path: str, old: list[str], new: list[str]) -> str:
    """A unified diff of a whole small file (`old` empty: the file is created)."""
    source = "/dev/null" if not old else f"a/{path}"
    header = f"--- {source}\n+++ b/{path}\n@@ -{1 if old else 0},{len(old)} +1,{len(new)} @@\n"
    return header + "".join(f"-{line}\n" for line in old) + "".join(f"+{line}\n" for line in new)


@pytest.fixture
def fake(tmp_path):
    """A fake Chromium tree, a patch folder with an empty series and a component folder."""
    tree = tmp_path / "src"
    (tree / "dir").mkdir(parents=True)
    (tree / "a.txt").write_text("alpha\n", encoding="utf-8")
    (tree / "dir" / "b.txt").write_text("beta\n", encoding="utf-8")
    (tree / "c.txt").write_text("gamma\n", encoding="utf-8")
    patches = tmp_path / "patches"
    (patches / "luzarix").mkdir(parents=True)
    (patches / "series").write_text("", encoding="utf-8")
    component = tmp_path / "component"
    (component / "core").mkdir(parents=True)
    (component / "core" / "x.h").write_text("// x\n", encoding="utf-8")
    return {"tree": tree, "patches": patches, "component": component, "state": tmp_path / "state"}


def write_series(patches: Path, items: dict[str, str]) -> None:
    for name, text in items.items():
        (patches / "luzarix" / name).write_text(text, encoding="utf-8")
    (patches / "series").write_text("".join(f"luzarix/{name}\n" for name in items), encoding="utf-8")
