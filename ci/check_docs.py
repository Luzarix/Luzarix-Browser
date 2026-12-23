"""Checks the documents of the repository: every relative link in a Markdown file points to an existing file, and
every row of the registers (`docs/conflicts.md`, `docs/surfaces.md`) names its owner work unit, and every risk of
`docs/conflicts.md` the test that exists for it (or why there is none: `closed`, `later`).

Usage: python ci/check_docs.py   (exit code 1 when a check fails)
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)\)")
FENCE = re.compile(r"^```.*?^```", re.S | re.M)
EXTERNAL = ("http://", "https://", "mailto:", "#")
REGISTERS = ("docs/conflicts.md", "docs/surfaces.md")
RISKS = "docs/conflicts.md"
TEST_PATH = re.compile(r"`([\w./-]+/[\w.-]+)`")
REGISTER_ROW = re.compile(r"^\|\s*\d+[a-z]?\s*\|")


def markdown_files(root: Path) -> list[Path]:
    files = list(root.glob("*.md")) + list((root / "docs").rglob("*.md"))
    return sorted(set(files))


def links(text: str) -> list[str]:
    return LINK.findall(FENCE.sub("", text))


def broken_links(path: Path) -> list[str]:
    errors = []
    for target in links(path.read_text(encoding="utf-8")):
        if target.startswith(EXTERNAL):
            continue
        relative = target.split("#", 1)[0]
        if relative and not (path.parent / relative).exists():
            errors.append(f"{path.relative_to(REPO).as_posix()}: broken link {target}")
    return errors


def rows_without_owner(path: Path) -> list[str]:
    errors = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if REGISTER_ROW.match(line) and "WU-" not in line:
            number = line.split("|")[1].strip()
            errors.append(f"{path.relative_to(REPO).as_posix()}: row {number} has no owner work unit")
    return errors


def risks_without_test(path: Path) -> list[str]:
    errors = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not REGISTER_ROW.match(line):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split(" | ")]
        number, test = cells[0], cells[-1]
        named = TEST_PATH.findall(test)
        missing = [name for name in named if not (REPO / name).exists()]
        if missing or not (named or test.startswith(("closed", "later"))):
            reason = f"names a missing test: {', '.join(missing)}" if missing else "names no test"
            errors.append(f"{path.relative_to(REPO).as_posix()}: row {number} {reason}")
    return errors


def main() -> int:
    files = markdown_files(REPO)
    errors = [error for path in files for error in broken_links(path)]
    for register in REGISTERS:
        path = REPO / register
        if path.exists():
            errors += rows_without_owner(path) + (risks_without_test(path) if register == RISKS else [])
        else:
            errors.append(f"{register}: missing")
    for error in errors:
        print(f"docs: {error}")
    print(f"docs: {len(files)} files, {len(errors)} problems")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
