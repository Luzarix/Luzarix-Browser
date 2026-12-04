"""Measures the footprint of the Luzarix patch series on upstream Chromium files: how many files outside
`luzarix/` the patches touch and how many lines they add or remove. A growing footprint makes every Chrome version
update slower, so the number is reported for every change and every release.

Usage: python ci/patch_footprint.py [--json]   (always exit code 0 unless the series names a missing patch)
"""

from __future__ import annotations

import json
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PATCHES = REPO / "engine" / "patches"
OWN_PREFIX = "luzarix/"


def read_series(series: Path) -> list[str]:
    lines = series.read_text(encoding="utf-8").splitlines() if series.exists() else []
    return [line.strip() for line in lines if line.strip() and not line.strip().startswith("#")]


def touched_lines(diff: str) -> dict[str, int]:
    """Changed lines per upstream file of one unified diff (files under `luzarix/` are not counted)."""
    counts: dict[str, int] = {}
    current = None
    for line in diff.splitlines():
        if line.startswith("+++ "):
            path = line[4:].split("\t")[0].strip()
            path = path[2:] if path.startswith(("a/", "b/")) else path
            current = None if path == "/dev/null" or path.startswith(OWN_PREFIX) else path
            if current is not None:
                counts.setdefault(current, 0)
        elif line.startswith("--- ") or line.startswith("diff ") or line.startswith("@@"):
            continue
        elif current is not None and line[:1] in ("+", "-"):
            counts[current] += 1
    return counts


def measure(patches_dir: Path) -> dict:
    files: dict[str, int] = {}
    names = read_series(patches_dir / "series")
    for name in names:
        patch = patches_dir / name
        if not patch.exists():
            raise FileNotFoundError(f"the series names a missing patch: {name}")
        for path, count in touched_lines(patch.read_text(encoding="utf-8")).items():
            files[path] = files.get(path, 0) + count
    return {"patches": len(names), "files": len(files), "lines": sum(files.values()), "per_file": files}


def main() -> int:
    try:
        result = measure(PATCHES)
    except FileNotFoundError as error:
        print(f"patch footprint: {error}")
        return 1
    if "--json" in sys.argv:
        print(json.dumps(result, indent=2, sort_keys=True))
    else:
        print(f"patch footprint: {result['patches']} patches, {result['files']} upstream files, "
              f"{result['lines']} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
