"""When the supervisor starts the next job of a chain, and when it leaves a chain alone."""

from __future__ import annotations

import ci_supervisor as supervisor
from ci_supervisor import Decision, Run, State
from ci_verdict import Verdict

STATE = State(run_id=100, created="2026-12-16T10:00:00Z")


def run(number, conclusion="failure", status="completed", created="2026-12-16T11:00:00Z"):
    return Run(number, status, conclusion, created)


def retryable():
    return Verdict("fetch", 1, True, "a repeat may pass")


def refused():
    return Verdict("build", 1, False, "the compiler rejected our code")


def test_a_run_in_progress_is_left_to_finish():
    assert supervisor.decide([run(101, "", "in_progress")], STATE, {}).action == "wait"


def test_without_a_state_there_is_no_chain():
    assert supervisor.decide([run(101, "success")], None, {}).action == "idle"


def test_a_state_whose_next_job_died_is_resumed():
    decision = supervisor.decide([run(101)], STATE, {101: None})
    assert decision == Decision("resume", "1 failed tries so far", 100)


def test_a_state_nobody_ran_from_is_resumed():
    assert supervisor.decide([], STATE, {}).action == "resume"


def test_a_failure_that_cannot_pass_on_a_repeat_stops_the_chain():
    decision = supervisor.decide([run(101)], STATE, {101: refused()})
    assert decision.action == "stop" and "rejected our code" in decision.reason


def test_a_job_cancelled_by_hand_is_not_started_again():
    assert supervisor.decide([run(101, "cancelled")], STATE, {}).action == "stop"


def test_three_failed_tries_in_a_row_are_given_up():
    runs = [run(101, created="2026-12-16T11:00:00Z"), run(102, created="2026-12-16T12:00:00Z"),
            run(103, created="2026-12-16T13:00:00Z")]
    verdicts = {101: retryable(), 102: retryable(), 103: None}
    assert supervisor.decide(runs, STATE, verdicts).action == "give_up"


def test_a_later_success_means_the_chain_finished():
    runs = [run(101, "success"), run(99, "failure", created="2026-12-16T09:00:00Z")]
    assert supervisor.decide(runs, STATE, {}).action == "idle"


def test_a_later_run_that_built_nothing_does_not_end_the_chain():
    # 2026-12-17: job 3 of a chain died (the runner was lost), then a nightly run planned, built nothing and succeeded.
    nightly = Run(102, "completed", "success", "2026-12-16T12:00:00Z", built=False)
    runs = [nightly, run(101, "failure")]
    assert supervisor.decide(runs, STATE, {101: None}) == Decision("resume", "1 failed tries so far", 100)


def test_only_successful_runs_after_the_state_are_asked_whether_they_built(monkeypatch):
    asked = []
    monkeypatch.setattr(supervisor, "stage_ran", lambda _repository, run_id: asked.append(run_id) or False)
    runs = [run(101, "success"), run(102, "failure"), run(99, "success", created="2026-12-16T09:00:00Z")]
    known = supervisor.with_stage_known("owner/name", runs, STATE)
    assert asked == [101]
    assert [each.built for each in known] == [False, True, True]


def test_runs_before_the_state_do_not_count_as_tries():
    old = [run(n, created="2026-12-16T09:00:00Z") for n in (90, 91, 92)]
    assert supervisor.decide(old, STATE, {}).action == "resume"


def test_the_next_job_is_started_with_the_inputs_of_the_chain():
    chain = {"sha": "abc", "ref": "engine/chromium-160", "release": True, "merge_branch": True, "smoke": False, "hop": 3}
    arguments = supervisor.resume_arguments(chain, 100)
    assert arguments[:5] == ["workflow", "run", "engine-build.yml", "--ref", "engine/chromium-160"]
    fields = dict(pair.split("=", 1) for pair in arguments[5:] if "=" in pair)
    assert fields == {"resume_run": "100", "sha": "abc", "gate": "false", "release": "true", "merge_branch": "true",
                      "smoke": "false", "hop": "4"}


def test_a_chain_without_a_record_still_resumes_on_the_main_branch():
    arguments = supervisor.resume_arguments({}, 100)
    assert arguments[3:5] == ["--ref", "main"] and "resume_run=100" in arguments
