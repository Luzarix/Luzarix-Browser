"""How a built engine behaves beside Google's own Chrome of the same version, before it is released (ADR 0019). Chrome
for Testing and the engine, its profile left with Chrome's own values, visit the same pages on the same computer
(`drift_observe.py`); Google's Chrome of the version profiles run on until now visits them too. Two kinds of findings:

- `behaviour`: the engine answers otherwise than Chrome, and `engine/fingerprint/known.json` does not explain it. Every
  profile would show it, whatever its values;
- `moved`: Chrome answers otherwise than in its last version at a place where a profile's own value stands (`replaced`
  in `known.json`). Nothing fails there by itself: the engine goes on giving the value it always gave.

Each finding needs an answer in `engine/fingerprint/answers/<version>.json` (`drift_findings.py`); the exit code is 1
while one has none. Written are `<out>/behaviour.md` and `.json`, and what every browser showed (`seen-*.json`).

Usage: python engine/build/drift_check.py --out <folder> --exe <chrome.exe> [--browsers <folder>] [--visits 2]
"""

from __future__ import annotations

import argparse
import fnmatch
import json
import re
import sys
from pathlib import Path

import chrome_for_testing
import chrome_launches
from chrome_surface_check import switches_of
from common import Pins
from drift_compare import Answers, Difference, answers_of, differences
from drift_findings import FINGERPRINT, Finding, last_before, read_record, write_outcome
from drift_observe import observe

# A browser unpacked into a folder may not be read by the sandbox's processes; the launches are part of the engine.
CHROME = ["--no-sandbox", "--disable-field-trial-config"]
DIFFERS = "The engine, left with Chrome's own values, answers otherwise than Google's Chrome of the same version."
MOVED = "Chrome answers otherwise than before where a profile's own value stands in its place."


def fits(pattern: str, value: str) -> bool:
    """`*` stands for anything; every other character for itself (values are full of brackets)."""
    return re.fullmatch(".*".join(map(re.escape, pattern.split("*"))), value, re.DOTALL) is not None


def explained(difference: Difference, known: list[dict]) -> bool:
    return any(fits(entry["path"], difference.path) and fits(entry["chrome"], difference.old)
               and fits(entry["engine"], difference.new) for entry in known)


def by_surface(kind: str, found: list[Difference], why: str) -> list[Finding]:
    """A finding per surface (the first part of the path; of the walked members and values, the first two)."""
    groups: dict[str, list[str]] = {}
    for difference in found:
        parts = difference.path.split("/")
        broad = parts[0] in ("members", "values", "answers", "headers")
        groups.setdefault(" ".join(parts[:3 if parts[0] == "members" else 2 if broad else 1]), []).append(
            difference.line())
    return [Finding(kind, name, tuple(lines), why) for name, lines in sorted(groups.items())]


def judge(chrome: list[Answers], engine: list[Answers], before: list[Answers] | None, known: dict) -> list[Finding]:
    ours = [difference for difference in differences(chrome, engine, known["measured"])
            if not explained(difference, known["differences"])]
    theirs = [difference for difference in differences(before, chrome, known["measured"]) if before
              and any(fnmatch.fnmatchcase(difference.path, pattern) for pattern in known["replaced"])] if before else []
    return by_surface("behaviour", ours, DIFFERS) + by_surface("moved", theirs, MOVED)


def seen_by(exe: Path, switches: list[str], visits: int, out: Path, name: str) -> list[Answers]:
    seen = observe(exe, switches, visits, profile=name == "engine")
    answers = [answers_of(visit, chrome_for_testing.version_of(exe)) for visit in seen]
    (out / f"seen-{name}.json").write_text(json.dumps(answers, indent=0, sort_keys=True, ensure_ascii=False),
                                           encoding="utf-8")
    return answers


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--exe", type=Path, required=True, help="the engine")
    parser.add_argument("--browsers", type=Path, help="where Google's Chromes are kept (default: <out>/browsers)")
    parser.add_argument("--visits", type=int, default=2)
    parser.add_argument("--against", help="another version than the last compared one to look for `moved` answers")
    args = parser.parse_args(argv)
    args.out.mkdir(parents=True, exist_ok=True)
    version, browsers = Pins.read().chromium, args.browsers or args.out / "browsers"
    if chrome_for_testing.version_of(args.exe) != version:
        raise SystemExit(f"the engine is {chrome_for_testing.version_of(args.exe)}, pinned is {version}")
    before = last_before(version)
    earlier = args.against or (before.version if before else None)
    chrome_switches = [*CHROME, *switches_of(chrome_launches.OUT.read_text(encoding="utf-8"))]
    chrome = seen_by(chrome_for_testing.fetch(version, browsers), chrome_switches, args.visits, args.out, "chrome")
    engine = seen_by(args.exe, [], args.visits, args.out, "engine")
    old = seen_by(chrome_for_testing.fetch(earlier, browsers), chrome_switches, args.visits, args.out, "before") \
        if earlier else None
    known = json.loads((FINGERPRINT / "known.json").read_text(encoding="utf-8"))
    title = f"Engine {version} beside Google's Chrome" + (f", and Chrome {earlier} before it" if earlier else "")
    return 1 if write_outcome(args.out, "behaviour", title, judge(chrome, engine, old, known),
                              read_record(version)) else 0


if __name__ == "__main__":
    sys.exit(main())
