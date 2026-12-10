"""The engine checks runner: every check names a script that exists; the summary table lists each result."""

from __future__ import annotations

import engine_checks


def test_every_check_runs_an_existing_script():
    for name, arguments in engine_checks.CHECKS.items():
        assert (engine_checks.BUILD / arguments[0]).exists(), name


def test_the_summary_table_has_a_row_per_check():
    text = engine_checks.table([{"check": "probe", "passed": True, "minutes": 0.2},
                                {"check": "leaks", "passed": False, "minutes": 11.0}], "159.0.8154.58")
    assert "| probe | pass | 0.2 |" in text and "| leaks | FAIL | 11.0 |" in text
