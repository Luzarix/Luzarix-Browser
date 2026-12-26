"""The steps ninja still has to run are recorded with a packed state and compared when it is unpacked."""

from __future__ import annotations

import pytest

import ci_progress
import common


@pytest.fixture
def tree(tmp_path):
    state = tmp_path / common.Pins.read().chromium / "state"
    state.mkdir(parents=True)
    return tmp_path


def steps(monkeypatch, number):
    monkeypatch.setattr(ci_progress, "remaining_steps", lambda *_args, **_kw: number)


def test_the_total_of_the_first_progress_line_is_the_steps_to_run():
    assert ci_progress.TOTAL.search("[1/32636] CXX obj/a.obj\n[2/32636] CXX obj/b.obj\n")[1] == "32636"
    assert ci_progress.TOTAL.search("ninja: no work to do.\n") is None


def test_a_state_packed_with_its_remaining_steps_is_read_back(monkeypatch, tree):
    steps(monkeypatch, 32000)
    assert ci_progress.record(str(tree), "official", 2) == 32000
    steps(monkeypatch, 32050)
    assert ci_progress.check(str(tree), "official") == (32050, 32000)


def test_a_first_job_has_nothing_to_compare_with(monkeypatch, tree):
    steps(monkeypatch, 58953)
    assert ci_progress.check(str(tree), "official") == (58953, None)


def test_a_restore_that_made_the_build_much_longer_is_refused(monkeypatch, tree):
    steps(monkeypatch, 20000)
    ci_progress.record(str(tree), "official", 1)
    steps(monkeypatch, 58953)
    with pytest.raises(ci_progress.StateInvalid, match="58953"):
        ci_progress.check(str(tree), "official")


def test_a_chain_that_goes_on_with_other_sources_may_be_longer(monkeypatch, tree):
    steps(monkeypatch, 18618)
    ci_progress.record(str(tree), "official", 3)
    monkeypatch.setattr(ci_progress.channel, "inputs_hash", lambda _engine: "other")
    steps(monkeypatch, 24000)
    assert ci_progress.check(str(tree), "official") == (24000, None)


def test_a_few_steps_redone_after_the_series_is_applied_again_are_allowed(monkeypatch, tree):
    steps(monkeypatch, 20000)
    ci_progress.record(str(tree), "official", 1)
    steps(monkeypatch, 20000 + ci_progress.SLACK - 1)
    ci_progress.check(str(tree), "official")


def fake_ninja(monkeypatch, answers):
    """`dry_run` answering from a list of (arguments, output); records what was asked."""
    asked = []

    def dry_run(_root, _config, arguments):
        asked.append(arguments)
        return answers[len(asked) - 1]

    monkeypatch.setattr(ci_progress, "dry_run", dry_run)
    return asked


def test_a_dry_run_that_only_regenerates_is_repeated_after_the_real_regeneration(monkeypatch):
    asked = fake_ninja(monkeypatch, ["[1/1] Regenerating ninja files\n", "", "[1/52025] CXX a.obj\n"])
    assert ci_progress.remaining_steps(None, "official") == 52025
    assert asked == [["-n", "chrome"], ["build.ninja"], ["-n", "chrome"]]


def test_a_dry_run_that_lists_the_build_is_taken_as_it_is(monkeypatch):
    asked = fake_ninja(monkeypatch, ["[1/300] CXX a.obj\n"])
    assert ci_progress.remaining_steps(None, "official") == 300
    assert len(asked) == 1


def test_a_finished_build_has_no_steps_left(monkeypatch):
    fake_ninja(monkeypatch, ["ninja: no work to do.\n"])
    assert ci_progress.remaining_steps(None, "official") == 0
