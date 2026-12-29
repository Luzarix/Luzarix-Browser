"""How a built engine behaves beside Google Chrome of the same version, before it is released (ADR 0019). Google Chrome,
the one people have (`google_chrome.py`), and the engine visit the same pages on the same computer (`drift_observe.py`).
Three kinds of findings:

- `behaviour`: the engine, its profile left with Chrome's own values, answers otherwise than Google Chrome, and
  `engine/fingerprint/known.json` does not explain it. Every profile would show it, whatever its values;
- `trace`: a profile that describes this very computer (`drift_models.twin`) answers otherwise than Google Chrome on it.
  The engine leaves it where it puts a profile's values in place of the computer's;
- `moved`: Chrome answers otherwise than in its last version at a place where a profile's own value stands (`replaced`
  in `known.json`). Nothing fails there by itself: the engine goes on giving the value it always gave. Google gives out
  no older Google Chrome, so Chrome for Testing of both versions answers here (`chrome_for_testing.py`).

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
from collections.abc import Callable
from pathlib import Path

import chrome_for_testing
import chrome_launches
import google_chrome
from chrome_surface_check import switches_of
from common import Pins
from drift_compare import Answers, Difference, answers_of, differences
from drift_findings import FINGERPRINT, Finding, last_before, read_record, write_outcome
from drift_models import named, twin
from drift_observe import ProfileSession, observe

# Chrome for Testing, unpacked into a folder, may not be read by the sandbox's processes.
TESTING = ["--no-sandbox", "--disable-field-trial-config"]
DIFFERS = "The engine, left with Chrome's own values, answers otherwise than Google Chrome of the same version."
TRACE = "A profile that describes this computer answers otherwise than Google Chrome on it."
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


def traces(chrome: list[Answers], engine: list[Answers], same: list[Answers], known: dict) -> list[Finding]:
    """What the profile of this computer (`same`) alone answers otherwise."""
    everywhere = {(difference.path, difference.new) for difference in differences(chrome, engine, known["measured"])}
    reasons = known["differences"] + known["traces"]
    found = [difference for difference in differences(chrome, same, known["measured"])
             if (difference.path, difference.new) not in everywhere and not explained(difference, reasons)]
    return by_surface("trace", found, TRACE)


def judge(chrome: list[Answers], engine: list[Answers], versions: tuple[list[Answers], list[Answers]] | None,
          known: dict) -> list[Finding]:
    """`versions`: what Chrome for Testing of the last version and of this one answered."""
    ours = [difference for difference in differences(chrome, engine, known["measured"])
            if not explained(difference, known["differences"])]
    theirs = [difference for difference in differences(*versions, known["measured"])
              if any(fnmatch.fnmatchcase(difference.path, pattern) for pattern in known["replaced"])] if versions else []
    return by_surface("behaviour", ours, DIFFERS) + by_surface("moved", theirs, MOVED)


def offers_films(answers: list[Answers]) -> bool:
    """Whether Chrome offers PlayReady on this computer: then the one the engine claims offers it too (row 17)."""
    return any(path.startswith("answers/protection/com.microsoft.playready.recommendation plain/")
               for visit in answers for path in visit)


def seen_by(exe: Path, version: str, switches: list[str], visits: int, out: Path, name: str,
            opened: Callable[[], ProfileSession] | None = None) -> list[Answers]:
    return told(observe(exe, switches, visits, opened), version, out, name)


def told(seen: list[dict], version: str, out: Path, name: str) -> list[Answers]:
    answers = [answers_of(visit, version) for visit in seen]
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
    launches = switches_of(chrome_launches.OUT.read_text(encoding="utf-8"))   # part of the engine
    genuine = google_chrome.fetch(version, browsers)
    visits = observe(genuine, launches, args.visits)
    chrome = told(visits, google_chrome.version_of(genuine), args.out, "chrome")
    engine, same = (seen_by(args.exe, version, [], args.visits, args.out, name,
                            lambda model=model: ProfileSession(args.exe, model))
                    for name, model in (("engine", named(offers_films(chrome))),
                                        ("twin", twin(visits[0]["contexts"]["main"]))))
    both = [chrome_for_testing.fetch(each, browsers) for each in (earlier, version)] if earlier else []
    versions = tuple(seen_by(exe, chrome_for_testing.version_of(exe), [*TESTING, *launches], args.visits, args.out,
                             name)
                     for exe, name in zip(both, ("before", "testing"))) or None
    known = json.loads((FINGERPRINT / "known.json").read_text(encoding="utf-8"))
    title = f"Engine {version} beside Google Chrome" + (f", and Chrome {earlier} before it" if earlier else "")
    found = judge(chrome, engine, versions, known) + traces(chrome, engine, same, known)
    return 1 if write_outcome(args.out, "behaviour", title, found, read_record(version)) else 0


if __name__ == "__main__":
    sys.exit(main())
