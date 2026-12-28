"""The engine checks in parts: on GitHub each part has a runner of its own, so the checks of a package take about as long
as the longest of them. `join` puts the parts' results together again and names every check that no part has run."""

from __future__ import annotations

import json
from pathlib import Path

# Minutes on a hosted runner (run 52022966261) of the checks that take longer than most.
LONG = {"leaks": 10.3, "tracer": 2.3, "surfaces": 2.2, "offscreen_popups": 2.0, "parity": 1.4, "names": 1.4,
        "own_pages": 1.0, "unseen": 1.0, "focus": 1.0, "input": 0.8, "frame": 0.8, "closed_network": 0.8,
        "background": 0.7, "attention": 0.7}
SHORT = 0.3


def part(names: list[str], number: int, count: int) -> list[str]:
    """The checks of part `number` (from 1) of `count`, in their own order: the longest first to the part that has the
    least to do."""
    if not 1 <= number <= count:
        raise ValueError(f"there is no part {number} of {count}")
    parts: list[list[str]] = [[] for _ in range(count)]
    for name in sorted(names, key=lambda name: -LONG.get(name, SHORT)):
        min(parts, key=lambda some: sum(LONG.get(one, SHORT) for one in some)).append(name)
    return [name for name in names if name in parts[number - 1]]


def part_number(text: str) -> tuple[int, int]:
    """`2/3` as an argument."""
    number, count = (int(piece) for piece in text.split("/"))
    return number, count


def join(folder: Path, names: list[str]) -> dict:
    """One summary of the parts' (`summary-<number>.json` in `folder`); a check without a result has failed."""
    parts = [json.loads(path.read_text(encoding="utf-8")) for path in sorted(folder.glob("summary-*.json"))]
    results = {result["check"]: result for some in parts for result in some["results"]}
    missing = [name for name in names if name not in results]
    lost = [{"check": name, "passed": False, "exit_code": None, "minutes": 0, "log": "no part has run it"}
            for name in missing]
    ordered = [results[name] for name in names if name in results] + lost
    return {"engine": parts[0]["engine"] if parts else "?", "profile": parts[0]["profile"] if parts else "ci",
            "results": ordered, "passed": sum(result["passed"] for result in ordered),
            "failed": [name for some in parts for name in some["failed"]] + missing}
