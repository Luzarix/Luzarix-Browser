"""The daily look at what Google switches for every Chrome without a new version."""

from __future__ import annotations

import chrome_launches as cl
import launch_watch


def header(**switched: bool) -> str:
    found = {name: cl.Launch(on, "Study / Launch") for name, on in switched.items()}
    return cl.header(found, "159.0.8154.113", "serial")


def test_nothing_is_told_while_the_engine_carries_what_google_switched():
    assert launch_watch.difference(header(GlobalPrivacyControlApi=True), header(GlobalPrivacyControlApi=True)) is None


def test_a_feature_switched_since_is_told_with_the_way_to_follow():
    now = header(FencedFrames=False, GlobalPrivacyControlApi=True)
    found = launch_watch.difference(header(FencedFrames=False), now)
    assert found.lines == ("+ on GlobalPrivacyControlApi",)
    text = launch_watch.told("159.0.8154.113", found)
    assert "every Chrome 159:" in text and "+ on GlobalPrivacyControlApi" in text and "engine-build" in text


def test_the_same_change_has_the_same_id_and_another_one_another():
    ours = header(FencedFrames=False)
    one, again, other = (launch_watch.difference(ours, header(**now)) for now in (
        {"A": True, "FencedFrames": False}, {"FencedFrames": False, "A": True}, {"FencedFrames": True}))
    assert one.id == again.id != other.id
