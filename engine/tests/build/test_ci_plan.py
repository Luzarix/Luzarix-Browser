"""Whether an engine build run goes on, and what the release notes carry back to the next nightly run."""

from __future__ import annotations

import ci_channel as channel
import ci_plan

SAME = "ab" * 32
OTHER = "cd" * 32


def test_a_run_that_continues_a_chain_always_goes_on():
    assert ci_plan.decide("workflow_dispatch", "123", busy=True, inputs=SAME, released=SAME, publishing=True)[0]


def test_a_started_run_waits_for_the_running_chain():
    go, why = ci_plan.decide("workflow_dispatch", "", busy=True, inputs=SAME, released=None, publishing=True)
    assert not go and "another engine build" in why


def test_a_hand_started_run_builds_even_when_nothing_changed():
    assert ci_plan.decide("workflow_dispatch", "", busy=False, inputs=SAME, released=SAME, publishing=True)[0]


def test_the_nightly_run_builds_only_what_changed_since_the_release():
    assert not ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=SAME, publishing=True)[0]
    assert ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=OTHER, publishing=True)[0]
    assert ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=None, publishing=True)[0]


def test_the_nightly_run_rests_while_releases_are_held_back():
    go, why = ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=None, publishing=False)
    assert not go and "held back" in why
    assert ci_plan.decide("workflow_dispatch", "", busy=False, inputs=SAME, released=None, publishing=False)[0]


def test_the_newest_engine_release_is_found_by_version_and_build():
    tags = ["engine-channel", "v1.0.0", "engine-158.0.8127.107-lb9", "engine-159.0.8154.58-lb2",
            "engine-159.0.8154.58-lb10"]
    assert ci_plan.newest_release(tags) == "engine-159.0.8154.58-lb10"
    assert ci_plan.newest_release(["engine-channel"]) is None


def test_the_notes_carry_the_inputs_hash_the_nightly_run_compares():
    notes = ci_plan.notes_text(SAME, "| Check | Result |", "159.0.8154.58")
    assert channel.inputs_in(notes) == SAME and "| Check | Result |" in notes


class FakeGh:
    """`gh` answering from fixed JSON; records the calls."""

    def __init__(self, replies):
        self.replies, self.calls = replies, []

    def __call__(self, *arguments, check=True):
        self.calls.append(arguments)
        for key, text in self.replies.items():
            if key in " ".join(arguments):
                return type("Done", (), {"stdout": text})()
        return type("Done", (), {"stdout": ""})()


def test_of_two_runs_started_together_the_older_one_goes_on(monkeypatch):
    runs = '[{"databaseId": 10, "status": "in_progress"}, {"databaseId": 11, "status": "queued"}]'
    monkeypatch.setattr(ci_plan, "gh", FakeGh({"run list": runs, "run view": '{"jobs": []}'}))
    assert ci_plan.other_runs_active("o/r", 10) is False
    assert ci_plan.other_runs_active("o/r", 11) is True


def test_a_finished_older_run_does_not_block(monkeypatch):
    runs = '[{"databaseId": 5, "status": "completed"}]'
    monkeypatch.setattr(ci_plan, "gh", FakeGh({"run list": runs}))
    assert ci_plan.other_runs_active("o/r", 9) is False


def test_a_run_that_only_checks_its_package_does_not_block(monkeypatch):
    runs = '[{"databaseId": 5, "status": "in_progress"}]'
    checking = ('{"jobs": [{"name": "plan", "status": "completed"}, {"name": "stage", "status": "completed"}, '
                '{"name": "release / release", "status": "in_progress"}]}')
    monkeypatch.setattr(ci_plan, "gh", FakeGh({"run list": runs, "run view": checking}))
    assert ci_plan.other_runs_active("o/r", 9) is False
    building = checking.replace('"stage", "status": "completed"', '"stage", "status": "in_progress"')
    monkeypatch.setattr(ci_plan, "gh", FakeGh({"run list": runs, "run view": building}))
    assert ci_plan.other_runs_active("o/r", 9) is True


def test_a_build_from_scratch_drops_the_states_of_an_unfinished_chain(monkeypatch):
    listing = '{"artifacts": [{"id": 1, "expired": false}, {"id": 2, "expired": true}, {"id": 3, "expired": false}]}'
    fake = FakeGh({"actions/artifacts?name=engine-state": listing})
    monkeypatch.setattr(ci_plan, "gh", fake)
    assert ci_plan.drop_stale_states("o/r") == 2
    deleted = [c[-1] for c in fake.calls if "DELETE" in c]
    assert deleted == ["repos/o/r/actions/artifacts/1", "repos/o/r/actions/artifacts/3"]
