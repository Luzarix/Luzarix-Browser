"""Why Chrome's own DNS client gave a name to its fallback, read from the engine's net log (a part of `leak_check.py`):
how each question for the name ended, and whether the whole network process stood still meanwhile. A process that got no
processor for a second and a half finds the time of its questions over before it reads the answers that lie there; any
Chrome does on such a computer, and neither the engine nor the gateway is to blame. Everything else is a fault.
"""

from __future__ import annotations

import json
import re
from pathlib import Path

# Milliseconds without a single event of the process. A question alone makes one every second: it is asked again.
STANDSTILL = 1500
TRANSACTION = "DNS_TRANSACTION"
BEGIN, END = 1, 2
KINDS = {1: "A", 28: "AAAA", 65: "HTTPS"}
# Every event is a line that ends like this.
TAIL = re.compile(r'"time":"(\d+)","type":(\d+)\}[],}]*\s*$')
PREFIX = '{"constants":'
DECODER = json.JSONDecoder()


def reasons(net_log: Path, names: set[str]) -> dict:
    """{names: {name: its questions}, standstills: [{at, took}]}, milliseconds from the log's first event."""
    asked: dict[int, dict] = {}
    standstills: list[dict] = []
    first = last = None
    with net_log.open(encoding="utf-8", errors="replace") as lines:
        constants = DECODER.raw_decode(next(lines)[len(PREFIX):])[0]
        errors = {number: name for name, number in constants["netError"].items()}
        transaction = constants["logEventTypes"][TRANSACTION]
        for line in lines:
            tail = TAIL.search(line, max(0, len(line) - 90))
            if not tail:
                continue
            at = int(tail[1])
            first = at if first is None else first
            if last is not None and at - last >= STANDSTILL:
                standstills.append({"at": last - first, "took": at - last})
            last = max(at, last or at)
            if int(tail[2]) == transaction:
                note(asked, DECODER.raw_decode(line)[0], at - first, errors, names)
    found: dict[str, list[dict]] = {name: [] for name in sorted(names)}
    for question in asked.values():
        found[question.pop("name")].append(question)
    return {"names": found, "standstills": standstills}


def note(asked: dict[int, dict], event: dict, at: int, errors: dict[int, str], names: set[str]) -> None:
    """Keeps the beginning or the end of a question for one of `names`."""
    source, params = event["source"]["id"], event.get("params") or {}
    if event["phase"] == BEGIN and params.get("hostname") in names:
        kind = params.get("query_type")
        asked[source] = {"name": params["hostname"], "kind": KINDS.get(kind, kind), "at": at, "took": None, "end": None}
    elif event["phase"] == END and source in asked:
        error = params.get("net_error")
        asked[source] |= {"took": at - asked[source]["at"], "end": errors.get(error, error) if error else "ok"}


def held_up(found: dict) -> set[str]:
    """The names given up while the process stood still: a question for their addresses failed across such a time."""
    def across(question: dict) -> bool:
        end = question["at"] + question["took"] if question["took"] is not None else float("inf")
        return any(still["at"] < end and question["at"] < still["at"] + still["took"] for still in found["standstills"])
    return {name for name, questions in found["names"].items()
            if any(question["kind"] != "HTTPS" and question["end"] != "ok" and across(question)
                   for question in questions)}
