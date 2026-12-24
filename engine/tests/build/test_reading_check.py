"""Pure parts of the query, readable text and clipboard checks (WU-B5-03, WU-B5-05, WU-B4-06)."""

from __future__ import annotations

import json

import jsonschema

import clipboard_check
import reading_check
from tracer_check import SCHEMA


def run_of(text: str, number: int) -> dict:
    return {"ref": f"f0:n{number}", "role": "text", "text": text}


def model(texts: list[str]) -> dict:
    return {"nodes": [run_of(text, number) for number, text in enumerate(texts, 1)]}


def test_the_page_carries_a_paragraph_longer_than_a_cut_text():
    assert len(reading_check.long_text()) > 1000
    assert reading_check.long_text().encode() in reading_check.page()


def test_every_query_keeps_to_the_contract():
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    validator = jsonschema.Draft202012Validator({"$ref": "#/$defs/Query", "$defs": schema["$defs"]})
    for name, query, _ in reading_check.QUERIES:
        assert not list(validator.iter_errors(query)), name


def test_a_query_answer_is_compared_node_by_node():
    wanted = [{"role": "button", "name": "Menu"}]
    assert reading_check.query_problems("q", wanted, [{"role": "button", "name": "Menu", "tag": "button"}]) == []
    assert reading_check.query_problems("q", wanted, []) == ["q: 0 nodes instead of 1"]
    assert reading_check.query_problems("q", wanted, [{"role": "link", "name": "Menu"}]) == [
        "q: role is 'link' instead of 'button'"]


def test_readable_text_is_whole_and_holds_no_password():
    texts = [*reading_check.READABLE, reading_check.long_text()]
    assert reading_check.text_problems(model(texts)) == []
    cut = [*reading_check.READABLE, reading_check.long_text()[:1000]]
    assert reading_check.text_problems(model(cut)) == ["readable text: the long paragraph is not whole"]
    assert "readable text: a password" in reading_check.text_problems(model([*texts, reading_check.SECRET]))


def test_a_cut_model_says_so():
    assert reading_check.cut_problems({**model(["a"] * 5), "truncated": True}, 5) == []
    assert reading_check.cut_problems(model(["a"] * 5), 5)


def test_the_clipboard_check_names_what_failed():
    seen = {"set": {"text": clipboard_check.SET_TEXT}, "pasted": clipboard_check.SET_TEXT,
            "copied": {"text": "copied here", "html": "copied <b>here</b>"}, "cleared": {}, "computer_changes": 0}
    assert clipboard_check.failures(seen) == []
    assert clipboard_check.failures({**seen, "computer_changes": 1}) == ["the computer's clipboard is untouched"]


def test_the_queries_wait_for_the_cross_site_frame():
    answers = iter([[], [], [{"role": "link"}]])
    assert reading_check.wait_for_frames(lambda query: next(answers), pause=0)
    assert not reading_check.wait_for_frames(lambda query: [], limit=0, pause=0)
