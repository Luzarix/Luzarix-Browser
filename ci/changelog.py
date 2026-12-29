"""`CHANGELOG.md`: what changes for the people who use Luzarix Browser, a section per version, the newest first, with
"Unreleased" on top for what is not out yet. A section has the parts New, Improved and Fixed, each a list of one-line
entries. The text of a release on GitHub and what the manager shows of an update are taken from here (`ci/release.py`).
"""

from __future__ import annotations

import re
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
FILE = REPO / "CHANGELOG.md"
UNRELEASED = "Unreleased"
KINDS = ("New", "Improved", "Fixed")
LONGEST = 200   # letters of an entry: a line people read, not a report
SECTION = re.compile(r"^## (?P<name>\S+)(?: - (?P<date>\d{4}-\d{2}-\d{2}))?[ ]*$", re.M)
FIRST_STEPS = "https://github.com/Luzarix/Luzarix-Browser/blob/main/docs/guides/first-steps.md"
# Which file is for whom; everything else in a release is fetched by the program itself.
FILES = ("**Download:** `setup.exe` installs the program, `portable.zip` runs from its own folder, `cli.zip` is for "
         "developers. The program downloads the engine itself.")

Entries = dict[str, list[str]]


def entries_of(body: str, name: str) -> Entries:
    """The entries of a section by their kind; an entry may go over several lines in the file."""
    found: Entries = {}
    kind = None
    for line in body.splitlines():
        if line.startswith("### ") and line[4:].strip() in KINDS:
            kind = found.setdefault(line[4:].strip(), [])
        elif line.startswith("- ") and kind is not None:
            kind.append(line[2:].strip())
        elif line.startswith("  ") and kind:
            kind[-1] += " " + line.strip()
        elif line.strip():
            raise SystemExit(f"CHANGELOG.md, {name}: only entries under {', '.join(KINDS)}, not: {line}")
    if long := [entry for listed in found.values() for entry in listed if len(entry) > LONGEST]:
        raise SystemExit(f"CHANGELOG.md, {name}: say it shorter ({LONGEST} letters): {long[0]}")
    return {kind: listed for kind, listed in found.items() if listed}


def sections(text: str) -> dict[str, Entries]:
    """Every section of the file by its version."""
    marks = list(SECTION.finditer(text))
    ends = [mark.start() for mark in marks[1:]] + [len(text)]
    return {mark["name"]: entries_of(text[mark.end():end], mark["name"]) for mark, end in zip(marks, ends)}


def markdown(entries: Entries) -> str:
    return "\n\n".join(f"### {kind}\n\n" + "\n".join(f"- {entry}" for entry in entries[kind])
                       for kind in KINDS if kind in entries)


def plain(entries: Entries) -> str:
    """The entries for the manager, which shows them as they are."""
    return "\n\n".join(f"{kind}\n" + "\n".join(f"- {entry}" for entry in entries[kind])
                       for kind in KINDS if kind in entries)


def release_text(entries: Entries, chromium: str) -> str:
    """The text of a release on GitHub."""
    return f"{markdown(entries)}\n\n{FILES}\n\nChromium {chromium} · [First steps]({FIRST_STEPS})\n"


def released(text: str, version: str, date: str, chromium: str | None = None) -> str:
    """The file with a section of `version`. One that is written already stays as it is; else "Unreleased" becomes it,
    with a line about another `chromium`. Without anything to say there is no release."""
    found = sections(text)
    if found.get(version):
        return text
    entries = dict(found.get(UNRELEASED, {}))
    if chromium and not any(chromium in entry for listed in entries.values() for entry in listed):
        entries["Improved"] = [*entries.get("Improved", []), f"Updated to Chromium {chromium}."]
    if not entries:
        raise SystemExit(f"CHANGELOG.md says nothing about {version}: write what changes for people under {UNRELEASED}")
    marks = list(SECTION.finditer(text))
    top = next((mark for mark in marks if mark["name"] == UNRELEASED), None)
    begin = top.start() if top else marks[0].start() if marks else len(text)
    rest = [mark.start() for mark in marks if mark.start() > begin] if top else [begin]
    end = rest[0] if rest else len(text)
    made = f"## {UNRELEASED}\n\n## {version} - {date}\n\n{markdown(entries)}\n"
    return text[:begin] + made + ("\n" + text[end:] if text[end:] else "")
