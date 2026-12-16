"""One job of the CI chain: the time it may use, the outputs it writes, and what it does when ninja finishes, runs
out of time or fails."""

from __future__ import annotations

import time

import pytest

import ci_report
import ci_stage
import ci_verdict
import common


def test_ninja_gets_what_is_left_of_the_job_after_the_reserve():
    assert ci_stage.minutes_left(time.time()) == ci_stage.JOB_LIMIT_MINUTES - ci_stage.PACK_RESERVE_MINUTES
    assert ci_stage.minutes_left(time.time() - 60 * 60) == 250
    assert ci_stage.minutes_left(time.time() - 24 * 60 * 60) == 0


class Calls:
    """A chain job with its scripts replaced: records what ran, answers `build.py` with `build_code`; `prepared` is
    the code of a failing preparation stage."""

    def __init__(self, monkeypatch, tmp_path, build_code=0, prepared=0, stage="fetch"):
        self.ran, self.packed = [], []
        monkeypatch.setattr(ci_stage, "free_gib", lambda _path: 500)
        monkeypatch.setattr(ci_stage, "prepare", self.prepare_with(prepared, stage))
        monkeypatch.setattr(ci_stage, "publish_summary", lambda *_args: self.ran.append("summary"))
        monkeypatch.setattr(ci_stage.ci_state, "pack", lambda _root, out: self.packed.append(out))
        monkeypatch.setattr(ci_stage.ci_progress, "record", lambda *_args: 7000)
        monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: self.ran.append(script) or build_code)
        self.output = tmp_path / "output.txt"
        monkeypatch.setenv("GITHUB_OUTPUT", str(self.output))

    @staticmethod
    def prepare_with(code, stage):
        def prepare(*_args):
            if code:
                raise ci_stage.JobFailed(stage, code)

        return prepare

    def text(self):
        return self.output.read_text(encoding="utf-8") if self.output.exists() else ""


def run(tmp_path, *extra):
    return ci_stage.main(["--root", str(tmp_path / "lb"), "--state-out", str(tmp_path / "state"), *extra])


def read_verdict(tmp_path):
    return ci_verdict.read_verdict(tmp_path / "verdict.json")


def test_a_finished_build_says_so_and_packs_nothing(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path)
    assert run(tmp_path) == 0
    assert calls.text() == "finished=true\n" and calls.packed == [] and calls.ran == ["build.py"]


def test_a_job_out_of_time_packs_the_state_and_the_chain_goes_on(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, build_code=ci_stage.TIMEOUT_EXIT)
    assert run(tmp_path) == 0
    assert calls.text() == "finished=false\n" and calls.packed == [tmp_path / "state"]


def test_a_failed_build_fails_the_job_with_a_summary(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, build_code=1)
    assert run(tmp_path) == 1
    assert calls.text() == "" and calls.packed == [] and calls.ran[-1] == "summary"


def test_a_failed_preparation_stops_before_ninja(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, prepared=2)
    assert run(tmp_path) == 2
    assert "build.py" not in calls.ran


def test_a_job_with_almost_no_time_left_packs_without_building(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path)
    assert run(tmp_path, "--job-started", str(time.time() - 6 * 3600)) == 0
    assert calls.ran == [] and calls.text() == "finished=false\n" and calls.packed


def test_a_disk_too_small_for_chromium_is_refused(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path)
    monkeypatch.setattr(ci_stage, "free_gib", lambda _path: 20)
    with pytest.raises(SystemExit, match="does not fit"):
        run(tmp_path)


def test_a_download_that_broke_may_be_tried_again(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path, prepared=1, stage="fetch")
    assert run(tmp_path, "--verdict", str(tmp_path / "verdict.json")) == 1
    verdict = read_verdict(tmp_path)
    assert (verdict.stage, verdict.retry) == ("fetch", True)


def test_a_patch_that_does_not_apply_is_not_tried_again(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path, prepared=1, stage="apply")
    assert run(tmp_path, "--verdict", str(tmp_path / "verdict.json")) == 1
    assert read_verdict(tmp_path).retry is False


def test_a_build_without_a_failed_step_may_be_tried_again(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path, build_code=1)
    assert run(tmp_path, "--verdict", str(tmp_path / "verdict.json")) == 1
    assert (read_verdict(tmp_path).stage, read_verdict(tmp_path).retry) == ("build", True)


def test_a_compile_error_is_not_tried_again(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path, build_code=1)
    state = tmp_path / "lb" / common.Pins.read().chromium / "state"
    state.mkdir(parents=True)
    (state / "build-official-1.log").write_text("FAILED: obj/a.obj\nx.cc(1): error: nope\n", encoding="utf-8")
    assert run(tmp_path, "--verdict", str(tmp_path / "verdict.json")) == 1
    assert read_verdict(tmp_path).retry is False


def test_a_rehearsal_limits_ninja_to_its_budget(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path)
    budgets = []
    monkeypatch.setattr(ci_stage, "build", lambda root, config, minutes: budgets.append(minutes) or 0)
    assert run(tmp_path, "--budget-minutes", "12") == 0
    assert budgets == [12]


def test_ninja_after_the_gate_gets_only_what_the_gate_left(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path)
    clock = [1_000_000.0]
    monkeypatch.setattr(ci_stage.time, "time", lambda: clock[0])

    def gate(_root, _config, minutes):
        clock[0] += 100 * 60  # the gate took 100 minutes
        return 0

    budgets = []
    monkeypatch.setattr(ci_stage, "gate", gate)
    monkeypatch.setattr(ci_stage, "build", lambda root, config, minutes: budgets.append(minutes) or 0)
    assert run(tmp_path, "--gate", "--job-started", str(clock[0])) == 0
    whole = ci_stage.JOB_LIMIT_MINUTES - ci_stage.PACK_RESERVE_MINUTES
    assert budgets == [whole - 100]


def test_the_packed_state_carries_the_steps_still_to_run(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, build_code=ci_stage.TIMEOUT_EXIT)
    recorded = []
    monkeypatch.setattr(ci_stage.ci_progress, "record", lambda root, config, hop: recorded.append(hop) or 5)
    assert run(tmp_path, "--hop", "3") == 0
    assert recorded == [3] and calls.packed


def test_a_state_that_cannot_be_packed_fails_the_job(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path, build_code=ci_stage.TIMEOUT_EXIT)

    def broken(_root, _out):
        raise OSError("disk full")

    monkeypatch.setattr(ci_stage.ci_state, "pack", broken)
    assert run(tmp_path, "--verdict", str(tmp_path / "verdict.json")) == 1
    assert (read_verdict(tmp_path).stage, read_verdict(tmp_path).retry) == ("pack", True)


def test_a_failure_of_the_gate_is_not_hidden_by_a_chunk_that_ran_out_of_time(monkeypatch):
    import touched

    monkeypatch.setattr(touched, "gate_targets", lambda *_args: ([f"obj/{n}.obj" for n in range(150)], []))
    answers = iter([1, ci_stage.TIMEOUT_EXIT, 0])
    monkeypatch.setattr(ci_stage, "run_script", lambda *args: next(answers))
    assert ci_stage.gate("root", "official", 60) == 1


def test_a_gate_that_only_ran_out_of_time_says_so(monkeypatch):
    import touched

    monkeypatch.setattr(touched, "gate_targets", lambda *_args: ([f"obj/{n}.obj" for n in range(150)], []))
    answers = iter([0, ci_stage.TIMEOUT_EXIT])
    monkeypatch.setattr(ci_stage, "run_script", lambda *args: next(answers))
    assert ci_stage.gate("root", "official", 60) == ci_stage.TIMEOUT_EXIT


def test_the_volumes_of_an_earlier_state_are_deleted_once_unpacked(monkeypatch, tmp_path):
    volumes = tmp_path / "state"
    volumes.mkdir()
    (volumes / "state.zip.001").write_bytes(b"x")
    unpacked, ran = [], []
    monkeypatch.setattr(ci_stage.ci_state, "unpack", lambda root, source: unpacked.append(source.exists()))
    monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: ran.append(script) or 0)
    monkeypatch.setattr(ci_stage.ci_progress, "check", lambda *_args: (900, 1000))
    ci_stage.prepare(str(tmp_path / "lb"), "official", volumes)
    assert unpacked == [True] and not volumes.exists()
    assert ran == ["fetch.py", "apply.py", "configure.py"]


def test_a_restore_that_makes_ninja_redo_the_work_stops_the_job(monkeypatch, tmp_path):
    volumes = tmp_path / "state"
    volumes.mkdir()
    monkeypatch.setattr(ci_stage.ci_state, "unpack", lambda root, source: None)
    monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: 0)

    def invalid(*_args):
        raise ci_stage.ci_progress.StateInvalid("ninja wants 58000 steps")

    monkeypatch.setattr(ci_stage.ci_progress, "check", invalid)
    with pytest.raises(ci_stage.JobFailed) as stopped:
        ci_stage.prepare(str(tmp_path / "lb"), "official", volumes)
    assert stopped.value.stage == "state"


def test_a_preparation_stage_names_itself_when_it_fails(monkeypatch, tmp_path):
    codes = {"fetch.py": 0, "apply.py": 1, "configure.py": 0}
    monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: codes[script])
    with pytest.raises(ci_stage.JobFailed) as stopped:
        ci_stage.prepare(str(tmp_path / "lb"), "official", None)
    assert (stopped.value.stage, stopped.value.code) == ("apply", 1)
