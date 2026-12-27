"""What the net log says of the names Chrome's own DNS client gave up."""

from __future__ import annotations

import json
from pathlib import Path

import name_reasons

CONSTANTS = {"logEventTypes": {"DNS_TRANSACTION": 7, "SOCKET": 8}, "netError": {"ERR_DNS_TIMED_OUT": -803}}


def event(source: int, at: int, kind: int, phase: int = 0, **params) -> str:
    # The order of the keys is Chrome's.
    entry = {**({"params": params} if params else {}), "phase": phase, "source": {"id": source, "type": 1},
             "time": str(at), "type": kind}
    return json.dumps(entry, separators=(",", ":"))


def written(folder: Path, *events: str) -> Path:
    path = folder / "net.json"
    path.write_text('{"constants":' + json.dumps(CONSTANTS) + ',\n"events": [\n' + ",\n".join(events) + "],\n"
                    + '"polledData": [{}]}\n', encoding="utf-8")
    return path


def asked(source: int, name: str, at: int, took: int, kind: int = 1, **end) -> list[str]:
    return [event(source, at, 7, 1, hostname=name, query_type=kind), event(source, at + took, 7, 2, **end)]


def test_a_question_that_runs_out_in_a_living_process_is_a_fault(tmp_path):
    begin, end = asked(1, "a.test", 1000, 3000, net_error=-803)
    log = written(tmp_path, begin, *(event(9, at, 8) for at in range(1100, 3900, 200)), end)
    found = name_reasons.reasons(log, {"a.test"})
    assert found["names"]["a.test"] == [{"kind": "A", "at": 0, "took": 3000, "end": "ERR_DNS_TIMED_OUT"}]
    assert found["standstills"] == [] and name_reasons.held_up(found) == set()


def test_a_process_that_stood_still_excuses_what_ran_out_then(tmp_path):
    late, fine = asked(1, "a.test", 1000, 2500, net_error=-803), asked(2, "b.test", 1010, 20)
    log = written(tmp_path, late[0], *fine, late[1], *asked(3, "c.test", 3600, 50, net_error=-803))
    found = name_reasons.reasons(log, {"a.test", "b.test", "c.test"})
    assert found["standstills"] == [{"at": 30, "took": 2470}]
    assert name_reasons.held_up(found) == {"a.test"}


def test_a_lost_https_record_alone_excuses_nothing(tmp_path):
    log = written(tmp_path, *asked(1, "a.test", 1000, 2500, 65, net_error=-803))
    assert name_reasons.held_up(name_reasons.reasons(log, {"a.test"})) == set()
