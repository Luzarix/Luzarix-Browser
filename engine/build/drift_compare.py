"""The answers of two browsers side by side (`drift_check.py`). Every answer is a path (`webgl/renderer`) and a value;
one that is the same in several contexts is told once. What is measured or drawn by chance differs from visit to visit:
two browsers differ only where no visit of one gave what a visit of the other did.
"""

from __future__ import annotations

import fnmatch
import hashlib
import json
import re
from dataclasses import dataclass

LONG = 160   # a longer value is told by its length and hash
ABSENT = "(nothing)"
Answers = dict[str, dict[str, str]]   # path → context → value


@dataclass(frozen=True)
class Difference:
    path: str
    old: str
    new: str
    contexts: tuple[str, ...]

    def line(self) -> str:
        return f"{self.path}: {self.old} -> {self.new} [{', '.join(self.contexts)}]"


def neutral(value: object, version: str, port: str) -> str:
    """The value without what differs by itself: the browser's own version and the port of the test's server."""
    text = value if isinstance(value, str) else json.dumps(value, ensure_ascii=False, sort_keys=True)
    major, build = version.split(".")[0], version.rpartition(".")[0]
    text = re.sub(rf"\b{re.escape(build)}\.\d+\b", "<version>", text)
    text = text.replace(f"{major}.0.0.0", "<major>.0.0.0").replace(f":{port}", ":<port>")
    return re.sub(rf"(v=|\"version\": )(\\?\"){major}\\?\"", r"\1\2<major>\2", text)


def flat(value: object, path: str = "") -> dict[str, object]:
    """The leaves of nested answers; a list is one answer, as a page sees its order too."""
    if not isinstance(value, dict) or not value:
        return {path: value}
    return {key: leaf for name, part in value.items()
            for key, leaf in flat(part, f"{path}/{name}" if path else str(name)).items()}


def answers_of(visit: dict, version: str) -> Answers:
    found: Answers = {}
    parts = {context: results for context, results in visit["contexts"].items()}
    parts["request"] = {"headers": visit["headers"]}
    for kind in ("tls", "quic", "datagrams"):
        # The first is a new visitor's; the ones after it may say more.
        parts["request"][kind] = visit["hellos"][kind][0] if visit["hellos"][kind] else {}
    for context, results in parts.items():
        for path, value in flat(results).items():
            found.setdefault(path, {})[context] = neutral(value, version, visit["port"])
    return found


def shortened(value: str) -> str:
    value = re.sub(r"\s+", " ", value)
    return value if len(value) <= LONG else f"{value[:60]}… ({len(value)} characters, " \
                                            f"{hashlib.sha256(value.encode()).hexdigest()[:10]})"


def told(old: set[str], new: set[str]) -> tuple[str, str]:
    """One value of each side; of two lists only what is not in both."""
    left, right = min(old), min(new)
    try:
        lists = json.loads(left), json.loads(right)
    except ValueError:
        return shortened(left), shortened(right)
    if not all(isinstance(part, list) for part in lists):
        return shortened(left), shortened(right)
    first, second = ([json.dumps(item, ensure_ascii=False) for item in part] for part in lists)
    gone, came = ([item for item in own if item not in other] for own, other in ((first, second), (second, first)))
    if not gone and not came:
        return "the same", "in another order"
    return shortened("without " + ", ".join(came) if came and not gone else ", ".join(gone)), \
        shortened(", ".join(came) if came else "without " + ", ".join(gone))


def differences(old: list[Answers], new: list[Answers], ignored: list[str]) -> list[Difference]:
    """Where no visit of one browser gave what a visit of the other did; `ignored` paths are measured, not told."""
    paths = sorted({path for visit in (*old, *new) for path in visit})
    found = []
    for path in paths:
        if any(fnmatch.fnmatchcase(path, pattern) for pattern in ignored):
            continue
        told_by: dict[tuple[str, str], list[str]] = {}
        contexts = sorted({context for visit in (*old, *new) for context in visit.get(path, {})})
        for context in contexts:
            left, right = ({visit.get(path, {}).get(context, ABSENT) for visit in visits} for visits in (old, new))
            chance = len(left) > 1 and len(right) > 1
            if not left & right and not chance:
                told_by.setdefault(told(left, right), []).append(context)
        found += [Difference(path, *values, tuple(where)) for values, where in told_by.items()]
    return found
