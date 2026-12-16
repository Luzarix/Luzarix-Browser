"""Whether an engine build run goes on, and what the release notes carry back to the next nightly run."""

from __future__ import annotations

import ci_channel as channel
import ci_plan

SAME = "ab" * 32
OTHER = "cd" * 32


def test_a_run_that_continues_a_chain_always_goes_on():
    assert ci_plan.decide("workflow_dispatch", "123", busy=True, inputs=SAME, released=SAME)[0]


def test_a_started_run_waits_for_the_running_chain():
    go, why = ci_plan.decide("workflow_dispatch", "", busy=True, inputs=SAME, released=None)
    assert not go and "another engine build" in why


def test_a_hand_started_run_builds_even_when_nothing_changed():
    assert ci_plan.decide("workflow_dispatch", "", busy=False, inputs=SAME, released=SAME)[0]


def test_the_nightly_run_builds_only_what_changed_since_the_release():
    assert not ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=SAME)[0]
    assert ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=OTHER)[0]
    assert ci_plan.decide("schedule", "", busy=False, inputs=SAME, released=None)[0]


def test_the_newest_engine_release_is_found_by_version_and_build():
    tags = ["engine-channel", "v1.0.0", "engine-158.0.8127.107-lb9", "engine-159.0.8154.58-lb2",
            "engine-159.0.8154.58-lb10"]
    assert ci_plan.newest_release(tags) == "engine-159.0.8154.58-lb10"
    assert ci_plan.newest_release(["engine-channel"]) is None


def test_the_notes_carry_the_inputs_hash_the_nightly_run_compares():
    notes = ci_plan.notes_text(SAME, "| Check | Result |", "159.0.8154.58")
    assert channel.inputs_in(notes) == SAME and "| Check | Result |" in notes
