"""What the pipeline reads of GitHub's releases."""

from __future__ import annotations

import json
import subprocess
from pathlib import Path

import pytest

import ci_github

ASSET = {"name": "updates.json", "size": 2, "state": "uploaded", "browser_download_url": "https://example.invalid/u"}


def answering(monkeypatch, *answers):
    """`gh` gives these answers one after another: a text, or a number for a failure. Returns the commands."""
    asked, left = [], list(answers)

    def run(command, **_):
        asked.append(command[1:])
        answer = left.pop(0)
        if command[2] == "download" and isinstance(answer, str):
            (Path(command[-1]) / "updates.json").write_text(answer, encoding="utf-8")
        failed = isinstance(answer, int)
        return subprocess.CompletedProcess(command, int(failed), "" if failed else answer, "HTTP 502" if failed else "")

    monkeypatch.setattr(ci_github.subprocess, "run", run)
    return asked


def test_every_page_of_the_releases_is_read(monkeypatch):
    pages = [[{"tag_name": "v0.1.1", "draft": True, "assets": [{**ASSET, "digest": "sha256:ab"}]}],
             [{"tag_name": "v0.1.0", "draft": False, "assets": [{**ASSET, "digest": None}]}]]
    asked = answering(monkeypatch, json.dumps(pages), "v0.1.0\n")
    first, second = ci_github.releases("o/r")
    assert (first.tag, first.draft, first.assets[0].digest) == ("v0.1.1", True, "sha256:ab")
    assert (second.tag, second.draft, second.assets[0].digest) == ("v0.1.0", False, "")
    assert ci_github.latest_tag("o/r", [first, second]) == "v0.1.0" and "repos/o/r/releases/latest" in asked[1]
    assert ci_github.latest_tag("o/r", [first]) is None and len(asked) == 2


def test_updates_that_are_missing_or_broken_are_never_made_anew(monkeypatch):
    answering(monkeypatch, '{"version": "0.1.0"}', 1, "{")
    assert ci_github.updates("o/r", None) is None
    assert ci_github.updates("o/r", "v0.1.0") == {"version": "0.1.0"}
    for _ in range(2):
        with pytest.raises(SystemExit, match="could not be read: nothing is changed"):
            ci_github.updates("o/r", "v0.1.0")


def test_a_failure_says_what_github_said(monkeypatch):
    answering(monkeypatch, 1)
    with pytest.raises(RuntimeError, match="gh release create: HTTP 502"):
        ci_github.gh("release", "create", "v0.1.1")
