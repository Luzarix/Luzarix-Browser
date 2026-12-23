"""The comparison of an engine page with a control page."""

from __future__ import annotations

import compare


def test_volatile_words_are_timings_clock_times_and_long_numbers():
    assert all(compare.is_volatile(word) for word in ("17.60ms", "3760.30", "09:58", "1797753909", "12s"))
    assert not any(compare.is_volatile(word) for word in ("6", "1920", "C9135F65", "Kiev", "159.0.8154.58"))


def test_only_in_shows_the_differing_span_with_the_words_before_it():
    engine = "Timezone Europe/Stockholm Canvas C9135F65 Uniqueness 100%".split()
    control = "Timezone Europe/Kiev Canvas C9135F65 Uniqueness 100%".split()
    assert compare.only_in(engine, control) == ["Timezone [Europe/Stockholm]"]
    assert compare.only_in(control, engine) == ["Timezone [Europe/Kiev]"]


def test_only_in_joins_neighbouring_words_and_ignores_volatile_ones():
    engine = "a b c host one two 17.60 ms end".split()
    control = "a b c host three 3.10 ms end".split()
    assert compare.only_in(engine, control) == ["b c host [one two]"]


def test_only_in_caps_a_span_and_drops_repeated_spans():
    own = ["x"] * 3 + [f"w{n}" for n in range(20)] + ["x"] + ["w0"]
    spans = compare.only_in(own, ["x"])
    assert spans and all(len(span.split("[")[1].split()) <= compare.MAX_SPAN_WORDS for span in spans)
    assert len(spans) == len(set(spans))


def test_a_site_with_equal_facts_is_the_same():
    lines = ["Signature C9135F659ED0DA6CF0536A566510131E", "Uniqueness 100%"]
    result = compare.compare_site("browserleaks-canvas", "ok", "ok", lines, list(lines))
    assert result.verdict == "same" and result.differing == [] and result.engine_only == []


def test_a_differing_fact_makes_the_site_differ():
    engine = ["Report 111 fonts and 77 unique metrics found"]
    control = ["Report 155 fonts and 117 unique metrics found"]
    result = compare.compare_site("browserleaks-fonts", "ok", "ok", engine, control)
    assert result.verdict == "differs"
    assert [(row.label, row.engine, row.control) for row in result.differing] == [
        ("fonts and metrics", "111 fonts and 77 unique metrics found", "155 fonts and 117 unique metrics found")]
    assert result.engine_only and result.control_only


def test_a_site_whose_page_is_missing_is_not_compared():
    result = compare.compare_site("creepjs", "ok", "failed: timeout", ["x"], [])
    assert result.verdict == "not compared" and result.rows == []


def test_a_site_without_readable_facts_has_no_facts_verdict():
    result = compare.compare_site("unknown-site", "ok", "ok", ["same text"], ["same text"])
    assert result.verdict == "no facts"


def test_the_limit_caps_the_other_values_and_counts_the_rest():
    engine = [word for n in range(10) for word in (f"unique{n}", "common")]
    result = compare.compare_site("unknown-site", "ok", "ok", engine, ["common"], limit=3)
    assert len(result.engine_only) <= 3 and result.more_only >= 1
