"""The site list and the page text of the two sources."""

from __future__ import annotations

import pytest

import pagetext
import sites


def test_site_names_are_unique_and_pages_are_https():
    assert len(set(sites.names())) == len(sites.names())
    assert all(site.url.startswith("https://") and site.settle_seconds > 0 for site in sites.SITES)


def test_select_keeps_the_order_of_the_list_and_rejects_unknown_names():
    assert [site.name for site in sites.select(["pixelscan", "creepjs"])] == ["creepjs", "pixelscan"]
    assert len(sites.select([])) == len(sites.SITES)
    with pytest.raises(ValueError, match="nosuch"):
        sites.select(["creepjs", "nosuch"])


def test_parse_list_drops_blanks():
    assert sites.parse_list(" creepjs, ,pixelscan,") == ["creepjs", "pixelscan"]
    assert sites.parse_list(None) == []


def test_model_lines_are_the_text_runs_in_order_without_repeats():
    model = {"nodes": [
        {"ref": "f0:n1", "role": "generic", "tag": "body", "text": "Title Value 1 Value 1"},
        {"ref": "f0:n2", "role": "text", "text": "Title"},
        {"ref": "f0:n3", "role": "text", "text": "  Value\n  1 "},
        {"ref": "f0:n4", "role": "text", "text": "Value 1"},
        {"ref": "f0:n5", "role": "button", "name": "Restart", "text": "Restart"},
        {"ref": "f0:n6", "role": "textbox", "name": "Search"},
        {"ref": "f0:n7", "role": "text", "text": ""},
    ]}
    assert pagetext.model_lines(model) == ["Title", "Value 1", "Search"]
    assert pagetext.model_lines({}) == []


def test_inner_text_lines_and_blob_collapse_whitespace():
    lines = pagetext.inner_text_lines("Signature\tC9135F\n\n  Uniqueness   100%\n")
    assert lines == ["Signature C9135F", "Uniqueness 100%"]
    assert pagetext.blob(lines) == "Signature C9135F Uniqueness 100%"


def test_the_two_sources_give_the_same_blob_when_they_only_cut_lines_differently():
    runs = pagetext.model_lines({"nodes": [{"role": "text", "text": "Browser:"},
                                           {"role": "text", "text": "Chrome 159.0.8154.58"}]})
    inner = pagetext.inner_text_lines("Browser:\nChrome 159.0.8154.58")
    assert pagetext.blob(runs) == pagetext.blob(inner)
