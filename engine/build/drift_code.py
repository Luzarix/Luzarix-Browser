"""The source code behind the values of a profile, compared between two Chromium versions (`drift_sources.py`): the files
`engine/fingerprint/watched.json` names, as a whole, and of the files our patches change the functions they work in. A
patch that carries over without a conflict may still sit in a function that does something else by now.

Comments, white space and `#include` lines do not count.
"""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
from collections.abc import Callable, Iterable
from pathlib import Path

from apply_series import series_patches
from common import ENGINE
from drift_findings import FINGERPRINT, Finding
from drift_tree import Tree
from rebase_sparse import file_sections

PATCHES = ENGINE / "patches"
NEAR = 15          # lines around a place that is in no function (a list, a header)
SEARCH = 300       # how far the layers below a patch may have moved its place
CODE = (".cc", ".cpp", ".mm", ".c")
BUILD_FILES = ("BUILD.gn", ".gni", "/DEPS")   # say how it is built, not what it does
HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")
IGNORED = re.compile(r"^\s*(//.*|\*.*|/\*.*|#include\b.*|#\s.*)?$")
Span = tuple[int, int]
Changes = list[tuple[Span, list[str]]]


def changes(old: str, new: str) -> Changes:
    """What changed: the lines of the old text concerned (1-based, inclusive; an insertion names the line before it) and
    the removed and added lines that count."""
    with tempfile.TemporaryDirectory(prefix="lb-drift-") as folder:
        paths = [Path(folder) / name for name in ("old", "new")]
        for path, text in zip(paths, (old, new)):
            path.write_text(text, encoding="utf-8", newline="\n")
        output = subprocess.run(["git", "diff", "--no-index", "--no-color", "-U0", "-w", *map(str, paths)],
                                capture_output=True, check=False).stdout.decode("utf-8", errors="replace")
    found: Changes = []
    for line in output.splitlines():
        if match := HUNK.match(line):
            start, count = int(match[1]), int(match[2] or 1)
            found.append(((start, start + max(count, 1) - 1), []))
        elif found and line[:1] in "+-" and not IGNORED.match(line[1:]):
            found[-1][1].append(f"{line[0]} {re.sub(chr(32) + '+', ' ', line[1:].strip())}")
    return [change for change in found if change[1]]


def function_around(lines: list[str], span: Span) -> Span:
    """The function (at the outermost level, as Chromium formats them) the lines lie in; for a place outside of any, the
    lines near it."""
    start, end = span
    first = next((n for n in range(min(start, len(lines)), 0, -1)
                  if re.match(r"[A-Za-z_~]", lines[n - 1]) and not lines[n - 1].startswith("namespace")), None)
    ended = first and any(line.startswith("}") for line in lines[first - 1:max(start - 1, first)])
    last = next((n for n in range(max(end, 1), len(lines) + 1) if lines[n - 1].startswith("}")), None)
    if first is None or ended or last is None or "{" not in "".join(lines[first - 1:last]):
        return max(start - NEAR, 1), min(end + NEAR, len(lines))
    return first, last


def places(section: str, text: str) -> list[Span]:
    """Where the hunks of one file's patch work in `text`, the file as Chromium has it: each hunk is looked for by its own
    lines near the number it names, as the layers below it move it."""
    lines, found = text.splitlines(), []
    stripped = [line.strip() for line in lines]
    for number, old, changed in hunks(section):
        if not changed:
            continue
        wanted = [line.strip() for line in old]
        tries = range(max(number - 1 - SEARCH, 0), min(number + SEARCH, len(lines)))
        at = max(tries, default=0, key=lambda n: (sum(a == b and a != "" for a, b in zip(wanted, stripped[n:])),
                                                  -abs(n - number + 1)))
        found.append((at + 1, min(at + len(old), len(lines))))
    return found


def hunks(section: str) -> list[tuple[int, list[str], bool]]:
    """Per hunk: the line it names, the lines it expects, whether it changes more than includes."""
    found: list[tuple[int, list[str], bool]] = []
    for line in section.splitlines():
        if match := HUNK.match(line):
            found.append((int(match[1]), [], False))
        elif found and line[:1] in (" ", "-", "+", ""):
            number, old, changed = found[-1]
            if line[:1] != "+":
                old.append(line[1:])
            counts = line[:1] in ("+", "-") and not IGNORED.match(line[1:])
            found[-1] = (number, old, changed or counts)
    return found


def in_places(found: Changes, spans: Iterable[Span]) -> Changes:
    spans = list(spans)
    return [change for change in found if any(change[0][0] <= end and start <= change[0][1] for start, end in spans)]


def compared(old: Tree, new: Tree, path: str, texts: tuple[dict, dict],
             where: Callable[[str], list[Span]] | None = None) -> list[str]:
    """The changed lines of one file (with `where`, only at those places of the old text), headed by its name."""
    before, after = texts[0].get(path), texts[1].get(path)
    if before == after:
        return []
    if after is None or before is None:
        return [f"{path}: {'gone' if after is None else 'came'} with Chromium {new.version}"]
    found = changes(before, after)
    if where:
        found = in_places(found, where(before))
    return [f"{path}:", *(line for _, lines in found for line in lines)] if found else []


def watched(old: Tree, new: Tree, surfaces: dict) -> list[Finding]:
    """A finding per surface whose files changed."""
    paths = [path for surface in surfaces.values() for path in surface["files"]]
    texts = (old.texts(paths), new.texts(paths))
    findings = []
    for name, surface in surfaces.items():
        lines = [line for path in surface["files"] for line in compared(old, new, path, texts)]
        if lines:
            findings.append(Finding("source", name, tuple(lines), surface["why"]))
    return findings


def patched(old: Tree, new: Tree, settings: dict, known: set[str]) -> list[Finding]:
    """A finding per patch of the named folders whose functions changed; files in `known` are compared as a whole already."""
    sections = {patch.relative_to(PATCHES).as_posix(): file_sections(patch.read_text(encoding="utf-8"))
                for patch in series_patches(PATCHES)}
    chosen = {name: files for name, files in sections.items() if name.startswith(tuple(settings["folders"]))}
    paths = {path for files in chosen.values() for path in files
             if path != "/dev/null" and not path.endswith(BUILD_FILES)} - known
    texts = (old.texts(paths), new.texts(paths))
    findings = []
    for name, files in chosen.items():
        lines: list[str] = []
        for path, section in files.items():
            def where(text: str, section: str = section, path: str = path) -> list[Span]:
                rows = text.splitlines()
                return [function_around(rows, span) if path.endswith(CODE)
                        else (max(span[0] - NEAR, 1), span[1] + NEAR) for span in places(section, text)]
            if path in paths and texts[0].get(path) is not None:
                lines += compared(old, new, path, texts, where)
        if lines:
            short = name.removeprefix("luzarix/").removesuffix(".patch")
            findings.append(Finding("patch", short, tuple(lines), settings["why"]))
    return findings


def code(old: Tree, new: Tree) -> list[Finding]:
    settings = json.loads((FINGERPRINT / "watched.json").read_text(encoding="utf-8"))
    known = {path for surface in settings["surfaces"].values() for path in surface["files"]}
    return watched(old, new, settings["surfaces"]) + patched(old, new, settings["patches"], known)
