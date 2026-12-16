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


def test_the_ci_profile_reports_the_gpu_bound_checks_without_failing_the_run():
    results = [{"check": "surfaces", "passed": False, "minutes": 3.0}, {"check": "leaks", "passed": True, "minutes": 1.0}]
    assert engine_checks.blocking_failures(results, ci=True) == []
    assert engine_checks.blocking_failures(results, ci=False) == ["surfaces"]
    assert "| surfaces | FAIL (reported only) | 3.0 |" in engine_checks.table(results, "159.0.8154.58", ci=True)


def test_every_check_of_the_ci_profile_exists_and_only_real_checks_are_exempt():
    assert engine_checks.REPORT_ONLY_IN_CI <= set(engine_checks.CHECKS)
    failing = [{"check": "leaks", "passed": False, "minutes": 1.0}]
    assert engine_checks.blocking_failures(failing, ci=True) == ["leaks"]
