"""The engine checks in parts, and their results together again."""

from __future__ import annotations

import json

import check_parts
import engine_checks
import pytest

NAMES = list(engine_checks.CHECKS)


def written(folder, number, results, failed=()):
    summary = {"engine": "159.0.8154.113", "profile": "ci", "results": results, "failed": list(failed)}
    (folder / f"summary-{number}.json").write_text(json.dumps(summary), encoding="utf-8")


def result(name, passed=True):
    return {"check": name, "passed": passed, "exit_code": 0 if passed else 1, "minutes": 0.1, "log": "output.log"}


def test_every_check_is_in_one_part():
    parts = [check_parts.part(NAMES, number, 3) for number in (1, 2, 3)]
    assert sorted(name for some in parts for name in some) == sorted(NAMES)


def test_no_part_takes_much_longer_than_the_longest_check():
    for number in (1, 2, 3):
        minutes = [check_parts.LONG.get(name, check_parts.SHORT) for name in check_parts.part(NAMES, number, 3)]
        assert sum(minutes) < 1.3 * check_parts.LONG["leaks"]


def test_the_long_checks_exist():
    assert set(check_parts.LONG) <= set(NAMES)


def test_a_part_that_does_not_exist_is_refused():
    assert check_parts.part_number("2/3") == (2, 3)
    with pytest.raises(ValueError):
        check_parts.part(NAMES, 4, 3)


def test_the_parts_together_are_one_run(tmp_path):
    for number in (1, 2, 3):
        written(tmp_path, number, [result(name) for name in check_parts.part(NAMES, number, 3)])
    assert engine_checks.main(["--out", str(tmp_path), "--join"]) == 0
    summary = json.loads((tmp_path / "summary.json").read_text(encoding="utf-8"))
    assert [one["check"] for one in summary["results"]] == NAMES
    assert summary["passed"] == len(NAMES)


def test_a_failure_and_a_part_that_never_ran_fail_the_run(tmp_path):
    first = check_parts.part(NAMES, 1, 3)
    written(tmp_path, 1, [result(first[0], passed=False), *map(result, first[1:])], failed=[first[0]])
    assert engine_checks.main(["--out", str(tmp_path), "--join"]) == 1
    summary = json.loads((tmp_path / "summary.json").read_text(encoding="utf-8"))
    assert set(summary["failed"]) == {first[0], *(name for name in NAMES if name not in first)}
