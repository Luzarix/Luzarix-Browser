"""Checks the licences of every foreign crate the workspace is built from: a licence that would bind our own code
(GPL, AGPL, LGPL and the like) or an unknown one stops the build. `docs/development/risks.md` row 14.

Usage: python ci/check_licences.py   (exit code 1 when a crate's licence is not in the list)
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
MANIFESTS = ("service/Cargo.toml", "apps/manager/src-tauri/Cargo.toml")
# Permissive licences; MPL-2.0 binds only the files it came with, which are used unchanged.
ALLOWED = {"0BSD", "Apache-2.0", "BSD-1-Clause", "BSD-2-Clause", "BSD-3-Clause", "BSL-1.0", "CC0-1.0",
           "CDLA-Permissive-2.0", "ISC", "MIT", "MIT-0", "MPL-2.0", "OpenSSL", "Unicode-3.0", "Unlicense", "Zlib"}


def allowed(expression: str) -> bool:
    """An SPDX expression: every part of an AND, one part of an OR; an exception (`WITH …`) only adds rights."""
    text = re.sub(r"\s+WITH\s+[\w.-]+", "", expression.replace("/", " OR "))
    while "(" in text:
        text, count = re.subn(r"\(([^()]*)\)", lambda inner: "MIT" if allowed(inner[1]) else "refused", text)
        if not count:
            return False
    return any(all(part.strip() in ALLOWED for part in choice.split(" AND ")) for choice in text.split(" OR "))


def crates(manifest: Path) -> list[dict]:
    """The foreign crates of a workspace, from its lock file (nothing is built)."""
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(manifest)]
    done = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", check=True, cwd=manifest.parent)
    return [package for package in json.loads(done.stdout)["packages"] if package["source"]]


def refused(packages: list[dict]) -> list[str]:
    return sorted(f"{p['name']} {p['version']}: {p['license'] or 'no licence named'}"
                  for p in packages if not allowed(p["license"] or ""))


def main() -> int:
    problems, count = [], 0
    for name in MANIFESTS:
        found = crates(REPO / name)
        count += len(found)
        problems += [f"{name}: {problem}" for problem in refused(found)]
    for problem in problems:
        print(f"licence: {problem}")
    print(f"licences: {count} crates, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
