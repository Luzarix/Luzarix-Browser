"""A commit comes into the default branch, also when that has gone on meanwhile."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import default_branch  # noqa: E402


def git(folder: Path, *arguments: str) -> str:
    return subprocess.run(["git", *arguments], cwd=folder, check=True, capture_output=True, text=True).stdout.strip()


def commit(folder: Path, name: str, text: str) -> str:
    (folder / name).write_text(text)
    git(folder, "add", name)
    git(folder, "commit", "--quiet", "-m", name)
    return git(folder, "rev-parse", "HEAD")


@pytest.fixture
def work(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A clone with a commit that its origin does not have."""
    for name in ("AUTHOR", "COMMITTER"):
        monkeypatch.setenv(f"GIT_{name}_NAME", "Test")
        monkeypatch.setenv(f"GIT_{name}_EMAIL", "test@example.com")
    git(tmp_path, "init", "--quiet", "--bare", "-b", "main", "origin")
    git(tmp_path, "clone", "--quiet", "origin", "other")
    commit(tmp_path / "other", "version", "0.1.0")
    git(tmp_path / "other", "push", "--quiet", "origin", "HEAD:main")
    git(tmp_path, "clone", "--quiet", "origin", "work")
    commit(tmp_path / "work", "version", "0.1.1")
    monkeypatch.chdir(tmp_path / "work")
    return tmp_path / "work"


def bring_in(work: Path) -> bool:
    return default_branch.bring_in(git(work, "rev-parse", "HEAD"), "main", "Version 0.1.1")


def test_a_branch_that_waited_simply_moves_on(work: Path):
    ours = git(work, "rev-parse", "HEAD")
    assert bring_in(work) and git(work, "ls-remote", "origin", "main").split()[0] == ours


def test_what_came_meanwhile_is_merged(work: Path):
    other = work.parent / "other"
    commit(other, "notes", "x")
    git(other, "push", "--quiet", "origin", "HEAD:main")
    assert bring_in(work)
    git(other, "pull", "--quiet", "origin", "main")
    assert (other / "version").read_text() == "0.1.1" and git(other, "log", "-1", "--format=%s") == "Version 0.1.1"


def test_what_does_not_go_together_changes_nothing(work: Path):
    other = work.parent / "other"
    theirs = commit(other, "version", "0.2.0")
    git(other, "push", "--quiet", "origin", "HEAD:main")
    assert not bring_in(work)
    assert git(work, "ls-remote", "origin", "main").split()[0] == theirs
