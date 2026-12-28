"""The public scan finds what must not go public and lets the harmless through. The samples are put together from
parts, so that no scan of the repository takes them for the real thing."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import scan_public  # noqa: E402

DEV = "Developer"


@pytest.mark.parametrize("line, rule", [
    (f"cd H:\\{DEV}\\chromium", "machine path"),
    ("see " + "M:/" + "Projects/Something", "machine path"),
    ("C:/Users/" + "admin/Desktop/x", "machine path"),
    ("write to someone@" + "proton.me", "e-mail address"),
    ("write to someone@" + "chrome.com", "e-mail address"),
    ("-----BEGIN " + "PRIVATE KEY-----", "private key"),
    ("token ghp_" + "abcdefghijklmnopqrstuvwxyz0123", "token"),
])
def test_what_must_not_go_public_is_found(line, rule):
    assert rule in scan_public.scan_line(line)


@pytest.mark.parametrize("line", [
    "C:/Users/me/Desktop/shop.lbprofile",
    "engine-bot@users.noreply.github.com",
    'const char kSendMessageFromValue[] = "gcm@chrome.com";',
    "Luzarix Browser <browser@luzarix.invalid>",
    "serde@1.0.228 and @types/node",
    "cd C:\\Program Files\\7-Zip",
    "the drive letter C: is the system drive",
    "ENGINE_ROOT: D:/lb",
    "D:\\lb\\<version>: sources and build output",
    "PACKAGE: D:/lb-package and STATE_OUT: D:/lb-state-out",
    "TEMP=D:/tmp",
    "C:\\Users\\runneradmin\\.cargo",
    "run: python engine/build/ci_pagefile.py --path 'D:\\pagefile.sys' --gib 32",
    'parser.add_argument("--path", default="D:\\\\pagefile.sys")',
])
def test_harmless_lines_pass(line):
    assert scan_public.scan_line(line) == []


def test_private_names_come_from_a_file_outside(tmp_path, monkeypatch):
    words = tmp_path / "words.txt"
    words.write_text("Project Falcon\nfalcon-[0-9]+\n", encoding="utf-8")
    monkeypatch.setenv("LB_PRIVATE_WORDS", str(words))
    monkeypatch.setattr(scan_public, "RULES", scan_public.RULES | scan_public.private_words())
    assert scan_public.scan_line("see falcon-12") == ["private name"]
    monkeypatch.delenv("LB_PRIVATE_WORDS")
    assert scan_public.private_words() == {}


def test_a_finding_names_the_file_and_the_line():
    found = scan_public.scan_text("docs/a.md", f"fine\nsee H:/{DEV}/x\n")
    assert len(found) == 1 and found[0].startswith("docs/a.md:2: machine path")


@pytest.mark.parametrize("line", ["cd D:/lbuilder", "D:/lb/../Projects", "D:/data/x", "D:/tmpfiles"])
def test_only_the_runner_folders_are_allowed_on_d(line):
    # `D:/lb/..` is a runner path followed by something else: it stays allowed; the others are a computer's folders.
    expected = [] if line.startswith("D:/lb/") else ["machine path"]
    assert scan_public.scan_line(line) == expected


def commit(folder, name, text, message, mail="someone@example.com"):
    (folder / name).write_text(text, encoding="utf-8")
    who = ["-c", "user.name=Someone", "-c", f"user.email={mail}", "-c", "commit.gpgsign=false"]
    subprocess.run(["git", "add", "-A"], cwd=folder, check=True)
    subprocess.run(["git", *who, "commit", "-q", "-m", message], cwd=folder, check=True)


def test_the_history_is_lines_messages_and_authors(monkeypatch, tmp_path):
    monkeypatch.setattr(scan_public, "REPO", tmp_path)
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    commit(tmp_path, "a.txt", "harmless", "First")
    assert scan_public.scan_history() == []
    commit(tmp_path, "a.txt", f"cd H:/{DEV}/x", "A path in a file")
    commit(tmp_path, "a.txt", "harmless", f"The path H:/{DEV} left the file")
    commit(tmp_path, "b.txt", "harmless", "By another address", mail="someone@" + "proton.me")
    kinds = [problem.split(":")[0] for problem in scan_public.scan_history()]
    assert len(kinds) == 3
    assert kinds[0].startswith("history a.txt") and kinds[1] == "history author"
    assert kinds[2].startswith("history message")
