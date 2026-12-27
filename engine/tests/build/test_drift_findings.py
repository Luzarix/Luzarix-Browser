"""Findings and their answers: the id follows the content, and a finding without a real answer holds the release."""

from __future__ import annotations

import drift_findings as df
import drift_sources
import pytest

BASE = {"ungoogled": "u", "ungoogled_windows": "w", "launches": []}
FINDING = df.Finding("api", "Screen", ("window:", "+   getter depth"))
OTHER = df.Finding("source", "webgl", ("a.cc:", "+ int a;"), "why it matters")
WHY = "the value comes from the screen of the profile"


def record(*answers: dict, version: str = "2.0.0.0", before: str | None = "1.0.0.0") -> df.Record:
    return df.Record(version, before, BASE, tuple(answers))


def test_the_id_changes_with_the_content_only():
    same = df.Finding("api", "Screen", FINDING.lines, "said otherwise")
    more = df.Finding("api", "Screen", (*FINDING.lines, "+   getter width"))
    assert FINDING.id == same.id and FINDING.id != more.id and FINDING.id.startswith("api:Screen:")


@pytest.mark.parametrize("answer, missing", [
    ({"answer": None, "why": None}, "`answer` is one of"),
    ({"answer": "follows", "why": "fine"}, "`why` says"),
    ({"answer": "changed", "why": WHY}, "names its `commit`"),
    ({"answer": "changed", "why": WHY, "commit": "abc1234"}, None),
    ({"answer": "no effect", "why": WHY}, None),
])
def test_an_answer_says_what_the_change_means_and_why(answer, missing):
    held = df.open_findings([FINDING], record({"id": FINDING.id, **answer}))
    assert (missing in held[0][1]) if missing else held == []


def test_a_finding_nobody_answered_holds_and_its_report_comes_first():
    answered = record({"id": FINDING.id, "answer": "follows", "why": WHY})
    assert [finding for finding, _ in df.open_findings([FINDING, OTHER], answered)] == [OTHER]
    text = df.report("Title", [FINDING, OTHER], answered)
    assert "2 findings, 1 without an answer" in text and text.index(OTHER.id) < text.index(FINDING.id)
    assert "why it matters" in text and f"follows. {WHY}" in text


def test_recording_again_keeps_the_answers_given(tmp_path):
    given = {"id": FINDING.id, "answer": "follows", "why": WHY}
    df.write_record(df.with_findings(record(given), [FINDING, OTHER]), tmp_path)
    kept = df.read_record("2.0.0.0", tmp_path)
    assert kept.answers == (given, {"id": OTHER.id, "answer": None, "why": None})
    assert df.with_findings(kept, [FINDING, OTHER]) == kept


def test_a_version_is_compared_with_the_newest_one_below_it(tmp_path):
    for version in ("9.0.0.0", "10.0.0.2", "10.0.0.10", "11.0.0.0"):
        df.write_record(record(version=version, before=None), tmp_path)
    assert df.last_before("11.0.0.0", tmp_path).version == "10.0.0.10"
    assert df.last_before("9.0.0.0", tmp_path) is None


@pytest.fixture
def repository(tmp_path, monkeypatch):
    """The answers in a folder of the test's own, one finding whenever two versions are compared."""
    for name in ("read_record", "last_before", "write_record"):
        monkeypatch.setattr(drift_sources, name, lambda subject, own=getattr(df, name): own(subject, tmp_path))
    monkeypatch.setattr(drift_sources, "compare", lambda *_: [FINDING])
    return tmp_path


def test_the_first_version_passes_and_the_next_one_waits_for_its_answers(repository):
    _, findings, own = drift_sources.judge("1.0.0.0", BASE, repository, record=True)
    assert findings == [] and own.compared_with is None
    _, findings, own = drift_sources.judge("2.0.0.0", BASE, repository, record=True)
    assert own.compared_with == "1.0.0.0" and df.open_findings(findings, own)
    df.write_record(record({"id": FINDING.id, "answer": "follows", "why": WHY}), repository)
    _, findings, own = drift_sources.judge("2.0.0.0", BASE, repository, record=False)
    assert df.open_findings(findings, own) == []


def test_a_version_nobody_compared_or_compared_with_other_pins_stops(repository):
    drift_sources.judge("1.0.0.0", BASE, repository, record=True)
    with pytest.raises(SystemExit, match="--record"):
        drift_sources.judge("2.0.0.0", BASE, repository, record=False)
    drift_sources.judge("2.0.0.0", BASE, repository, record=True)
    with pytest.raises(SystemExit, match="--record"):
        drift_sources.judge("2.0.0.0", {**BASE, "launches": ["on More"]}, repository, record=False)


def test_a_version_compared_in_between_makes_the_comparison_stale(repository):
    drift_sources.judge("1.0.0.0", BASE, repository, record=True)
    drift_sources.judge("3.0.0.0", BASE, repository, record=True)
    drift_sources.judge("2.0.0.0", BASE, repository, record=True)
    with pytest.raises(SystemExit, match="2.0.0.0 is the last version"):
        drift_sources.judge("3.0.0.0", BASE, repository, record=False)
    drift_sources.judge("3.0.0.0", BASE, repository, record=True)
    assert df.read_record("3.0.0.0", repository).compared_with == "2.0.0.0"
