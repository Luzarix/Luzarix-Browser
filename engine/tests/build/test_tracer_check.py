"""Pure parts of the tracer check (WU-A-08): the model summary, the p95 and the schema validation."""

from __future__ import annotations

import json

import jsonschema

import tracer_check


def validator():
    return jsonschema.Draft202012Validator(json.loads(tracer_check.SCHEMA.read_text(encoding="utf-8")))


def test_the_documented_example_is_a_valid_model():
    example = tracer_check.SCHEMA.parent / "examples" / "tracer-login-form.json"
    assert tracer_check.schema_errors(json.loads(example.read_text(encoding="utf-8")), validator()) == []


def test_a_model_missing_its_members_is_reported():
    errors = tracer_check.schema_errors({"schema": "lbt/1"}, validator())
    assert errors and any("url" in e for e in errors)


def test_summary_counts_frames_and_shadow_nodes():
    model = {"frames": [{"index": 0}, {"index": 1, "cross_origin": True}],
             "nodes": [{"ref": "f0:n1", "shadow": "open"}, {"ref": "f0:n2", "shadow": "closed", "selectors": [1]},
                       {"ref": "f1:n3"}]}
    assert tracer_check.summary(model) == {"nodes": 3, "frames": 2, "cross_origin_frames": 1, "shadow_open": 1,
                                           "shadow_closed": 1, "with_selectors": 1}


def test_p95_of_few_values():
    assert tracer_check.p95([]) == 0.0
    assert tracer_check.p95([7.0]) == 7.0
    assert 18.0 <= tracer_check.p95([float(v) for v in range(1, 21)]) <= 21.0


def test_failures_name_missing_nodes_schema_errors_and_a_tracer_the_page_saw():
    local = {"has": {"email": True, "sign_in": False}, "schema_errors": [], "same_as_without_tracer": True}
    sites = [{"url": "https://a.example/", "interactive": {"schema_errors": ["nodes: bad"]}}, {"url": "x", "problem": "t"}]
    assert tracer_check.failures({"local": local, "sites": sites}) == [
        "local: no sign_in", "https://a.example/ interactive schema: nodes: bad"]
    local["same_as_without_tracer"] = False
    assert "local: the page saw the tracer" in tracer_check.failures({"local": local})


def test_a_late_answer_and_a_page_lost_beside_a_busy_frame_are_named():
    calm = {"replaced_ms": 40.0, "busy_ms": 10100.0, "button": True}
    assert tracer_check.failures({"restless": calm}) == []
    assert tracer_check.failures({"restless": {"replaced_ms": 5100.0, "busy_ms": 10100.0, "button": False}}) == [
        "restless: replaced_ms answered after 5100.0 ms", "restless: the page beside a busy frame is missing"]


def test_what_the_page_saw_is_compared_without_its_times():
    seen = {"mutations": 0, "events": {}, "when": [["focus", 12]]}
    assert tracer_check.same_seen(seen, seen | {"when": []})
    assert not tracer_check.same_seen(seen, seen | {"events": {"focus": 2}}) and not tracer_check.same_seen(seen, None)
