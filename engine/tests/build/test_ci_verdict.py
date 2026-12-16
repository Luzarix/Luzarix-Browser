"""Whether a failed job of the chain is worth trying again."""

from __future__ import annotations

import pytest

import ci_verdict


@pytest.mark.parametrize("stage", ["fetch", "configure", "pack", "unpack", "gate", "build"])
def test_a_failure_without_a_failed_step_may_pass_on_a_repeat(stage, tmp_path):
    assert ci_verdict.verdict_for(stage, 1, tmp_path).retry is True


@pytest.mark.parametrize("stage", ["apply", "state"])
def test_a_failure_that_repeats_unchanged_is_not_tried_again(stage, tmp_path):
    assert ci_verdict.verdict_for(stage, 1, tmp_path).retry is False


@pytest.mark.parametrize("stage", ["gate", "build"])
def test_a_failed_compile_step_is_not_tried_again(stage, tmp_path):
    (tmp_path / "build-official-1.log").write_text("[1/9] CXX a.obj\nFAILED: obj/a.obj\n", encoding="utf-8")
    verdict = ci_verdict.verdict_for(stage, 1, tmp_path)
    assert verdict.retry is False and "fix" in verdict.reason


def test_the_verdict_is_written_and_read_back(tmp_path):
    verdict = ci_verdict.verdict_for("fetch", 3, tmp_path)
    ci_verdict.write_verdict(tmp_path / "out" / "verdict.json", verdict)
    assert ci_verdict.read_verdict(tmp_path / "out" / "verdict.json") == verdict
    assert ci_verdict.read_verdict(tmp_path / "none.json") is None
