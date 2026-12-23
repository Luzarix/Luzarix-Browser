"""Engine against control, per site: the named facts of `facts.py` side by side, and the other values only one of the two
pages shows. Pure functions over page texts; the files are read by `rundata.py`.

The two sources cut lines differently (page model text runs against `innerText`), so the generic comparison works on
words: a word that one page has and the other lacks is shown with the words before it. Timings, long numbers, clock
times and candidate ports change with every load and are left out.
"""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import dataclass, field

import facts
import pagetext

EDGE = ".,;:()[]{}\"'"
VOLATILE = re.compile(r"^(?:\d+(?:\.\d+)?(?:ms|s)|\d{6,}|\d{1,2}:\d\d(?::\d\d)?|\d+\.\d{2})$")
CONTEXT_WORDS = 3
MAX_SPAN_WORDS = 8


@dataclass
class FactRow:
    label: str
    engine: str | None
    control: str | None

    @property
    def same(self) -> bool:
        return self.engine == self.control

    @property
    def found(self) -> bool:
        return self.engine is not None or self.control is not None


@dataclass
class SiteResult:
    site: str
    engine_status: str
    control_status: str
    rows: list[FactRow] = field(default_factory=list)
    engine_only: list[str] = field(default_factory=list)
    control_only: list[str] = field(default_factory=list)
    more_only: int = 0

    @property
    def compared(self) -> bool:
        return self.engine_status == "ok" and self.control_status == "ok"

    @property
    def differing(self) -> list[FactRow]:
        return [row for row in self.rows if row.found and not row.same]

    @property
    def verdict(self) -> str:
        if not self.compared:
            return "not compared"
        if self.differing:
            return "differs"
        return "same" if any(row.found for row in self.rows) else "no facts"


def words(text: str) -> list[str]:
    return [word for word in (part.strip(EDGE) for part in text.split(" ")) if word]


def is_volatile(word: str) -> bool:
    return bool(VOLATILE.match(word))


def only_in(own: list[str], other: list[str]) -> list[str]:
    """Spans of consecutive words of `own` that `other` lacks, each with the words before it as context."""
    available = Counter(word for word in other if not is_volatile(word))
    spans: list[str] = []
    start = None
    for index, word in enumerate([*own, ""]):
        missing = bool(word) and not is_volatile(word) and available[word] == 0
        if missing and start is None:
            start = index
        if not missing and start is not None:
            end = min(index, start + MAX_SPAN_WORDS)
            before = own[max(0, start - CONTEXT_WORDS):start]
            spans.append(f"{' '.join(before)} [{' '.join(own[start:end])}]".strip())
            start = None
    return list(dict.fromkeys(spans))


def compare_site(site: str, engine_status: str, control_status: str, engine_lines: list[str],
                 control_lines: list[str], limit: int = 25) -> SiteResult:
    result = SiteResult(site, engine_status, control_status)
    if not result.compared:
        return result
    engine, control = pagetext.blob(engine_lines), pagetext.blob(control_lines)
    engine_facts, control_facts = facts.extract(site, engine), facts.extract(site, control)
    result.rows = [FactRow(label, engine_facts[label], control_facts[label]) for label in engine_facts]
    engine_only = only_in(words(engine), words(control))
    control_only = only_in(words(control), words(engine))
    result.engine_only, result.control_only = engine_only[:limit], control_only[:limit]
    result.more_only = max(0, len(engine_only) - limit) + max(0, len(control_only) - limit)
    return result
