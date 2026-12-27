"""What a new Chromium changes for a page or a server, found in its source before the engine is built (ADR 0019).

The version the engine is pinned to is compared with the last one that was compared: what profiles run on. Looked at are
Chromium's own lists of everything a page can call (`drift_exposed.py`), the code behind the values of a profile
(`drift_code.py`), the layers between Chromium and our series (`drift_layers.py`). Every change is a finding; each needs an
answer in `engine/fingerprint/answers/<version>.json` (`drift_findings.py`).

`--record` writes that file: a place for the answer to each finding, and what the next version will be compared with.
Without it the command only judges, and the exit code is 1 while a finding has no answer. The report goes to
`<out>/sources.md`, the findings to `<out>/sources.json`.

Usage: python engine/build/drift_sources.py --out <folder> [--record] [--version <version>] [--cache <folder>]
"""

from __future__ import annotations

import argparse
import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import chrome_launches
from common import Pins, log, work_root
from drift_code import code
from drift_exposed import dictionaries, exposed, features
from drift_findings import (Finding, Record, last_before, open_findings, read_record, report, with_findings,
                            write_record)
from drift_layers import launched, ungoogled
from drift_tree import Tree


def base_of(pins: Pins) -> dict:
    """What the version is made of besides Chromium itself."""
    return {"ungoogled": pins.ungoogled, "ungoogled_windows": pins.ungoogled_windows,
            "launches": chrome_launches.listed(chrome_launches.OUT.read_text(encoding="utf-8"))}


def compare(before: Record, version: str, base: dict, cache: Path) -> list[Finding]:
    old, new = Tree(before.version, cache), Tree(version, cache)
    with ThreadPoolExecutor(4) as pool:   # mostly waiting for the network
        parts = [pool.submit(part, old, new) for part in (exposed, features, dictionaries, code)]
        parts.append(pool.submit(ungoogled, before.base, base, cache))
        findings = [finding for part in parts for finding in part.result()]
    return findings + launched(before.base, base)


def judge(version: str, base: dict, cache: Path, record: bool) -> tuple[str, list[Finding], Record]:
    """The title of the report, the findings and the answers there are. The first version has nothing before it."""
    own, before = read_record(version), last_before(version)
    if own and not record and own.compared_with != (before.version if before else None):
        raise SystemExit(f"{version} was compared with {own.compared_with}, but {before and before.version} is the last "
                         f"version before it: run with --record")
    findings = compare(before, version, base, cache) if before else []
    if record:
        answers = own.answers if own else ()
        own = with_findings(Record(version, before.version if before else None, base, answers), findings)
        log(f"{write_record(own).name}: {len(own.answers)} findings to answer in all")
    if own is None or own.base != base:
        raise SystemExit(f"{version} was not compared as it is pinned now: run with --record")
    return f"Source of Chromium {version}, compared with {before.version if before else 'nothing'}", findings, own


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--record", action="store_true", help="write the file for the answers")
    parser.add_argument("--version", help="another version than the pinned one: a look ahead, never recorded")
    parser.add_argument("--cache", type=Path, help="where files of Chromium are kept (default: <work root>/drift)")
    args = parser.parse_args(argv)
    pins, cache = Pins.read(), args.cache or work_root() / "drift"
    args.out.mkdir(parents=True, exist_ok=True)
    if args.version:
        before = last_before(args.version)
        title, own = f"A look ahead: Chromium {args.version} against {before.version}", None
        findings = compare(before, args.version, before.base, cache)
    else:
        title, findings, own = judge(pins.chromium, base_of(pins), cache, args.record)
    held = open_findings(findings, own)
    (args.out / "sources.md").write_text(report(title, findings, own), encoding="utf-8", newline="\n")
    (args.out / "sources.json").write_text(json.dumps(
        {"title": title, "findings": [{"id": f.id, "why": f.why, "lines": f.lines} for f in findings],
         "open": [finding.id for finding, _ in held]}, indent=1), encoding="utf-8")
    log(f"{title}: {len(findings)} findings, {len(held)} without an answer")
    return 1 if held else 0


if __name__ == "__main__":
    sys.exit(main())
