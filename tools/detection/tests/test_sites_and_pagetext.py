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


def test_the_readable_text_gives_the_main_document():
    text = ('page "Scan" https://scan.example/ rev 3\nTitle\n  Value\t1 \n\nframe rates differ\n'
            "frame f1 https://ads.example/slot cross-origin\nShoes\n")
    assert pagetext.reading_lines(text) == (["Title", "Value 1", "frame rates differ"], False)
    assert pagetext.reading_lines('page "" about:blank rev 1\nTitle\ntruncated\n') == (["Title"], True)
    assert pagetext.reading_lines("") == ([], False)


def test_inner_text_lines_and_blob_collapse_whitespace():
    lines = pagetext.inner_text_lines("Signature\tC9135F\n\n  Uniqueness   100%\n")
    assert lines == ["Signature C9135F", "Uniqueness 100%"]
    assert pagetext.blob(lines) == "Signature C9135F Uniqueness 100%"


def test_the_two_sources_give_the_same_blob_when_they_only_cut_lines_differently():
    runs, _ = pagetext.reading_lines('page "" https://scan.example/ rev 1\nBrowser: Chrome 159.0.8154.58\n')
    inner = pagetext.inner_text_lines("Browser:\nChrome 159.0.8154.58")
    assert pagetext.blob(runs) == pagetext.blob(inner)
