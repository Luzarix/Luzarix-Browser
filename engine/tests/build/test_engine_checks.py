"""The engine checks runner: every check names a script that exists; the summary table lists each result."""

from __future__ import annotations

import engine_checks


def test_a_given_engine_needs_no_work_root(monkeypatch, tmp_path):
    # The release job has an unpacked engine and no work root (2026-12-17: it stopped before the first check).
    monkeypatch.delenv("LB_ENGINE_ROOT", raising=False)
    monkeypatch.setattr(engine_checks.common, "LOCAL_CONFIG", tmp_path / "absent.json")
    checked = []
    passed = {"check": "tracer", "passed": True, "minutes": 0}
    monkeypatch.setattr(engine_checks, "run_check",
                        lambda name, exe, out, ci, turn: checked.append(exe) or passed)
    exe = tmp_path / "chrome.exe"
    assert engine_checks.main(["--exe", str(exe), "--out", str(tmp_path), "--only", "tracer", "--profile", "ci"]) == 0
    assert checked == [exe]


def test_a_repeated_check_keeps_the_results_of_every_round(monkeypatch, tmp_path):
    codes = iter([0, 1, 0])
    monkeypatch.setattr(engine_checks.subprocess, "run",
                        lambda command, **kwargs: type("Done", (), {"returncode": next(codes)})())
    asked = ["--exe", str(tmp_path / "chrome.exe"), "--out", str(tmp_path), "--only", "own_pages", "--times", "3"]
    assert engine_checks.main(asked) == 1
    assert sorted(one.name for one in tmp_path.iterdir() if one.is_dir()) == ["own_pages", "own_pages-2", "own_pages-3"]


def test_no_check_looks_for_a_work_root_while_it_reads_its_arguments():
    # A default computed in add_argument runs even when --exe is given: every check of the first release job stopped
    # on it (2026-12-17). The dev build is looked up only after the arguments, when none was given.
    for name, arguments in engine_checks.CHECKS.items():
        source = (engine_checks.BUILD / arguments[0]).read_text(encoding="utf-8")
        assert "default=common.work_root" not in source, name
        assert "common.dev_exe()" in source, name


def test_every_check_runs_an_existing_script():
    for name, arguments in engine_checks.CHECKS.items():
        assert (engine_checks.BUILD / arguments[0]).exists(), name


def test_the_summary_table_has_a_row_per_check():
    text = engine_checks.table([{"check": "probe", "passed": True, "minutes": 0.2},
                                {"check": "leaks", "passed": False, "minutes": 11.0}], "159.0.8154.58")
    assert "| probe | pass | 0.2 |" in text and "| leaks | FAIL | 11.0 |" in text


def test_the_ci_profile_reports_the_gpu_bound_checks_without_failing_the_run():
    results = [{"check": "frame_textures", "passed": False, "minutes": 3.0},
               {"check": "leaks", "passed": True, "minutes": 1.0}]
    assert engine_checks.blocking_failures(results, ci=True) == []
    assert engine_checks.blocking_failures(results, ci=False) == ["frame_textures"]
    assert "| frame_textures | FAIL (reported only) | 3.0 |" in engine_checks.table(results, "159.0.8154.58", ci=True)


def test_every_check_of_the_ci_profile_exists_and_only_real_checks_are_exempt():
    assert engine_checks.REPORT_ONLY_IN_CI <= set(engine_checks.CHECKS)
    failing = [{"check": "leaks", "passed": False, "minutes": 1.0}]
    assert engine_checks.blocking_failures(failing, ci=True) == ["leaks"]


def test_a_ci_runner_gives_parity_its_desktop(monkeypatch, tmp_path):
    seen = []
    monkeypatch.setattr(engine_checks.subprocess, "run",
                        lambda command, **kwargs: seen.append(command) or type("Done", (), {"returncode": 0})())
    engine_checks.run_check("parity", tmp_path / "chrome.exe", tmp_path, ci=True)
    engine_checks.run_check("parity", tmp_path / "chrome.exe", tmp_path / "local", ci=False)
    assert seen[0][-1] == "--on-desktop" and "--on-desktop" not in seen[1]
