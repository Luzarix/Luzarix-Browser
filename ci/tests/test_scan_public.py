"""The public scan finds what must not go public and lets the harmless through. The samples are put together from
parts: the history rewrite of a publication must not change the tests of the scan."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import scan_public  # noqa: E402

DEV = "Luzarix" + "Dev"
DATE = "07.11." + "2025"


@pytest.mark.parametrize("line, rule", [
    (f"cd H:\\{DEV}\\chromium", "machine path"),
    ("see " + "M:/" + "Projects/Something", "machine path"),
    ("C:/Users/" + "admin/Desktop/x", "machine path"),
    (f"read {DATE}/modules/browser", "internal document"),
    ("write to someone@" + "proton.me", "e-mail address"),
    ("-----BEGIN " + "PRIVATE KEY-----", "private key"),
    ("token ghp_" + "abcdefghijklmnopqrstuvwxyz0123", "token"),
])
def test_what_must_not_go_public_is_found(line, rule):
    assert rule in scan_public.scan_line(line)


@pytest.mark.parametrize("line", [
    "C:/Users/me/Desktop/shop.lbprofile",
    "engine-bot@users.noreply.github.com",
    "Luzarix Browser <browser@luzarix.invalid>",
    "serde@1.0.228 and @types/node",
    "cd C:\\Program Files\\7-Zip",
    "the drive letter C: is the system drive",
])
def test_harmless_lines_pass(line):
    assert scan_public.scan_line(line) == []


def test_a_finding_names_the_file_and_the_line():
    found = scan_public.scan_text("docs/a.md", f"fine\nsee H:/{DEV}/x\n")
    assert len(found) == 1 and found[0].startswith("docs/a.md:2: machine path")
