"""The profile file map (`engine/profile-files.json`, docs/reference/transfer.md) as the service reads it: which files of a
profile it does not know. Such a file stays behind when the profile moves, so every Chromium version is asked."""

from __future__ import annotations

import json
import re
from pathlib import Path

import common


def pattern(glob: str) -> re.Pattern[str]:
    """`*` within a name, `**` any folders."""
    parts = re.split(r"(\*\*/|\*\*|\*)", glob)
    known = {"**/": "(?:.*/)?", "**": ".*", "*": "[^/]*"}
    return re.compile("".join(known.get(part) or re.escape(part) for part in parts))


def unmapped(user_data: Path) -> list[str]:
    rules = json.loads((common.ENGINE / "profile-files.json").read_text(encoding="utf-8"))["rules"]
    globs = [pattern(rule["glob"]) for rule in rules]
    files = (path.relative_to(user_data).as_posix() for path in user_data.rglob("*") if path.is_file())
    return sorted(name for name in files if not any(glob.fullmatch(name) for glob in globs))
