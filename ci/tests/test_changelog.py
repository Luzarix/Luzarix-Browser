"""The changelog: its sections, and how a version gets one."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import changelog  # noqa: E402

TEXT = """# Changelog

What changes.

## Unreleased

### Fixed

- A window that
  stayed small.

### New

- Folders.

## 0.1.0 - 2026-12-28

### New

- First version.
"""


def test_the_changelog_of_the_repository_can_be_read():
    found = changelog.sections(changelog.FILE.read_text(encoding="utf-8"))
    assert changelog.UNRELEASED in found and found["0.1.0"]["New"]


def test_the_unreleased_lines_become_the_section_of_the_version():
    made = changelog.released(TEXT, "0.1.1", "2026-12-29")
    assert changelog.sections(made) == {
        "Unreleased": {}, "0.1.1": {"New": ["Folders."], "Fixed": ["A window that stayed small."]},
        "0.1.0": {"New": ["First version."]}}
    assert made.startswith("# Changelog\n\nWhat changes.\n\n## Unreleased\n\n## 0.1.1 - 2026-12-29\n\n### New\n")
    assert made.endswith(TEXT[TEXT.index("## 0.1.0"):])
    assert changelog.released(made, "0.1.1", "2027-01-01", "159.0.8154.150") == made   # it is written already


def test_another_chromium_gets_a_line_by_itself():
    quiet = changelog.released(changelog.released(TEXT, "0.1.1", "2026-12-29"), "0.1.2", "2026-12-30", "159.0.8154.150")
    assert changelog.sections(quiet)["0.1.2"] == {"Improved": ["Updated to Chromium 159.0.8154.150."]}
    written = TEXT.replace("- Folders.", "- Chromium 159.0.8154.150 with its new tab groups.")
    assert "Improved" not in changelog.sections(changelog.released(written, "0.1.1", "2026-12-29", "159.0.8154.150"))["0.1.1"]


def test_there_is_no_release_without_a_word_about_it():
    made = changelog.released(TEXT, "0.1.1", "2026-12-29")
    with pytest.raises(SystemExit, match="says nothing about 0.1.2"):
        changelog.released(made, "0.1.2", "2026-12-30")


@pytest.mark.parametrize("line", ["| Check | Result |", "### Internals", "Some prose.", "- " + "x" * 201])
def test_a_section_holds_short_entries_and_nothing_else(line: str):
    with pytest.raises(SystemExit, match="Unreleased"):
        changelog.sections(TEXT.replace("- Folders.", f"- Folders.\n{line}"))


def test_people_read_the_same_lines_on_github_and_in_the_manager():
    entries = changelog.sections(TEXT)["Unreleased"]
    assert changelog.release_text(entries, "159.0.8154.113") == (
        "### New\n\n- Folders.\n\n### Fixed\n\n- A window that stayed small.\n\n"
        f"{changelog.FILES}\n\nChromium 159.0.8154.113 · [First steps]({changelog.FIRST_STEPS})\n")
    assert changelog.plain(entries) == "New\n- Folders.\n\nFixed\n- A window that stayed small."
