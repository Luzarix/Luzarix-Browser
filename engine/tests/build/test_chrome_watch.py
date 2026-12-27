"""Choosing the next Chromium version of the engine: what counts as a move, and what a conflict report says."""

from __future__ import annotations

import chrome_watch
import rebase

LISTING = "\n".join([
    "aaaa\trefs/tags/158.0.8127.107-1",
    "bbbb\trefs/tags/159.0.8154.58-1",
    "cccc\trefs/tags/159.0.8154.58-1^{}",
    "dddd\trefs/tags/159.0.8154.58-2",
    "eeee\trefs/tags/not-a-version",
])


def test_an_annotated_tag_gives_its_commit_not_its_own_object():
    tags = chrome_watch.parse_tags(LISTING)
    assert tags == {"158.0.8127.107-1": "aaaa", "159.0.8154.58-1": "cccc", "159.0.8154.58-2": "dddd"}


def test_the_peeled_commit_wins_whatever_the_order_of_the_listing():
    reversed_listing = "\n".join(reversed(LISTING.splitlines()))
    assert chrome_watch.parse_tags(reversed_listing)["159.0.8154.58-1"] == "cccc"


def test_the_newest_revision_both_repositories_tag_is_taken():
    ungoogled = {"159.0.8154.58-1": "u1", "159.0.8154.58-2": "u2", "158.0.8127.107-1": "u0"}
    windows = {"159.0.8154.58-1": "w1", "158.0.8127.107-1": "w0"}
    move = chrome_watch.choose("159.0.8154.58", "158.0.8127.107", ungoogled, windows)
    assert move == {"move": True, "version": "159.0.8154.58", "tag": "159.0.8154.58-1", "ungoogled": "u1",
                    "ungoogled_windows": "w1"}


def test_a_chrome_without_its_ungoogled_tag_waits():
    decision = chrome_watch.choose("160.0.8200.10", "159.0.8154.58", {"159.0.8154.58-1": "u"}, {"159.0.8154.58-1": "w"})
    assert decision["move"] is False and "no tag for it yet" in decision["reason"]


def test_the_same_or_an_older_chrome_is_not_a_move():
    tags = {"159.0.8154.58-1": "x"}
    assert not chrome_watch.choose("159.0.8154.58", "159.0.8154.58", tags, tags)["move"]
    assert not chrome_watch.choose("158.0.8127.107", "159.0.8154.58", tags, tags)["move"]


def test_versions_compare_by_number_not_by_text():
    assert chrome_watch.version_tuple("159.0.8154.58") > chrome_watch.version_tuple("159.0.999.1")
    assert chrome_watch.version_tuple("159.0.8154.58-10") > chrome_watch.version_tuple("159.0.8154.58-9")


def test_the_conflict_report_names_only_the_patches_that_fail():
    report = {"version": "160.0.1.1", "folders": {"luzarix": {"patches": 2, "conflicting": 1}},
              "patches": [{"patch": "luzarix/10-a.patch", "applies": True, "failed": 0, "hunks": 3, "missing_files": 0,
                           "output": ""},
                          {"patch": "luzarix/20-b.patch", "applies": False, "failed": 2, "hunks": 5, "missing_files": 1,
                           "output": "Hunk #2 FAILED at 40."}]}
    text = chrome_watch.conflict_report(report)
    assert "20-b.patch" in text and "2 failed hunk(s) of 5" in text and "Hunk #2 FAILED" in text
    assert "10-a.patch" not in text


def test_a_version_only_a_few_have_is_left_alone():
    given_out = [{"version": "160.0.8195.45", "fraction": 0}, {"version": "160.0.8195.44", "fraction": 0.005},
                 {"version": "159.0.8154.109", "fraction": 0.99}, {"version": "159.0.8154.113", "fraction": 1}]
    assert rebase.widespread(given_out) == "159.0.8154.113"
