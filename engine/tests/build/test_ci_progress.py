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


def test_a_few_steps_redone_after_the_series_is_applied_again_are_allowed(monkeypatch, tree):
    steps(monkeypatch, 20000)
    ci_progress.record(str(tree), "official", 1)
    steps(monkeypatch, 20000 + ci_progress.SLACK - 1)
    ci_progress.check(str(tree), "official")
