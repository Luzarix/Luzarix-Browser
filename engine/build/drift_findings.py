"""A finding is one thing a move to a new Chromium changed that a page or a server may see (ADR 0019). Its id is made of
its content, so it stays the same from run to run and becomes another one when the change does. Every finding needs an
answer in `engine/fingerprint/answers/<version>.json`; this module reads and checks that file and writes the report.

The answers of a version also keep what it was compared by (its pins and the field-trial launches it carries): the next
version is compared with that, not with whatever happens to be checked out.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path

from common import ENGINE, log

FINGERPRINT = ENGINE / "fingerprint"
ANSWERS = FINGERPRINT / "answers"
# What a finding can mean for a profile. `changed` names the commit that dealt with it.
MEANINGS = ("no effect", "follows", "changed")
SHOWN = 40   # lines of a finding a report shows


@dataclass(frozen=True)
class Finding:
    kind: str
    name: str
    lines: tuple[str, ...]
    why: str = ""   # why this place matters

    @property
    def id(self) -> str:
        digest = hashlib.sha256("\n".join(self.lines).encode("utf-8")).hexdigest()
        return f"{self.kind}:{self.name}:{digest[:10]}"


@dataclass(frozen=True)
class Record:
    """`answers/<version>.json`."""

    version: str
    compared_with: str | None
    base: dict
    answers: tuple[dict, ...]


def version_key(version: str) -> tuple[int, ...]:
    return tuple(int(part) for part in version.split("."))


def read_record(version: str, folder: Path = ANSWERS) -> Record | None:
    path = folder / f"{version}.json"
    if not path.exists():
        return None
    value = json.loads(path.read_text(encoding="utf-8"))
    return Record(value["version"], value["compared_with"], value["base"], tuple(value["answers"]))


def write_record(record: Record, folder: Path = ANSWERS) -> Path:
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{record.version}.json"
    value = {"version": record.version, "compared_with": record.compared_with, "base": record.base,
             "answers": list(record.answers)}
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    return path


def last_before(version: str, folder: Path = ANSWERS) -> Record | None:
    """The newest version below `version` that was compared: what profiles run on until this one."""
    older = [path.stem for path in folder.glob("*.json") if version_key(path.stem) < version_key(version)]
    return read_record(max(older, key=version_key), folder) if older else None


def answer_fault(answer: dict) -> str | None:
    """What an answer lacks to count, None when it is one."""
    if answer.get("answer") not in MEANINGS:
        return f"`answer` is one of {', '.join(MEANINGS)}"
    if len(answer.get("why") or "") < 15:
        return "`why` says in a sentence what was looked at"
    if answer["answer"] == "changed" and not answer.get("commit"):
        return "`changed` names its `commit`"
    return None


def open_findings(findings: list[Finding], record: Record | None) -> list[tuple[Finding, str]]:
    """The findings that hold a release, each with what is missing."""
    given = {answer["id"]: answer for answer in record.answers} if record else {}
    held = []
    for finding in findings:
        fault = answer_fault(given[finding.id]) if finding.id in given else "no answer"
        if fault:
            held.append((finding, fault))
    return held


def with_findings(record: Record, findings: list[Finding]) -> Record:
    """The record with a place for the answer to every finding; answers already given stay."""
    known = {answer["id"] for answer in record.answers}
    blank = [{"id": finding.id, "answer": None, "why": None} for finding in findings if finding.id not in known]
    return Record(record.version, record.compared_with, record.base, (*record.answers, *blank))


def report(title: str, findings: list[Finding], record: Record | None) -> str:
    """Markdown: what still needs an answer first, with the changed lines; the answered ones as a list."""
    held = open_findings(findings, record)
    lines = [f"## {title}", ""]
    if not findings:
        return "\n".join([*lines, "Nothing a page or a server can see has changed.", ""])
    lines += [f"{len(findings)} findings, {len(held)} without an answer.", ""]
    for finding, fault in held:
        shown = [line[:200] for line in finding.lines[:SHOWN]]
        more = len(finding.lines) - len(shown)
        lines += [f"### `{finding.id}`", "", *([finding.why, ""] if finding.why else []), f"Missing: {fault}.", "",
                  "```diff", *shown, *([f"… {more} more lines"] if more > 0 else []), "```", ""]
    given = {answer["id"]: answer for answer in record.answers} if record else {}
    held_ids = {finding.id for finding, _ in held}
    lines += [f"- `{finding.id}`: {given[finding.id]['answer']}. {given[finding.id]['why']}"
              for finding in findings if finding.id not in held_ids]
    return "\n".join(lines) + "\n"


def write_outcome(folder: Path, name: str, title: str, findings: list[Finding], record: Record | None) -> int:
    """Writes `<name>.md` and `<name>.json`; returns how many findings hold a release."""
    held = [finding.id for finding, _ in open_findings(findings, record)]
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}.md").write_text(report(title, findings, record), encoding="utf-8", newline="\n")
    value = {"title": title, "open": held,
             "findings": [{"id": finding.id, "why": finding.why, "lines": finding.lines} for finding in findings]}
    (folder / f"{name}.json").write_text(json.dumps(value, indent=1, ensure_ascii=False) + "\n", encoding="utf-8",
                                         newline="\n")
    log(f"{title}: {len(findings)} findings, {len(held)} without an answer")
    return len(held)
