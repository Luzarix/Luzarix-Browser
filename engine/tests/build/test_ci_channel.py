"""Build numbers, the channel list and the inputs hash of a release."""

from __future__ import annotations

import ci_channel as channel
import pytest
from common import ENGINE

REPO = "owner/lb"


def test_a_version_never_released_starts_at_build_one():
    assert channel.next_build("159.0.8154.58", ["engine-158.0.8127.107-lb4", "engine-channel", "v1.0.0"]) == 1


def test_the_next_build_follows_the_highest_one_of_the_same_version():
    tags = ["engine-159.0.8154.58-lb1", "engine-159.0.8154.58-lb10", "engine-159.0.8154.58-lb2",
            "engine-158.0.8127.107-lb7"]
    assert channel.next_build("159.0.8154.58", tags) == 11


def test_the_latest_release_goes_first_and_older_ones_are_ordered_by_version():
    first = channel.channel_with(None, REPO, "158.0.8127.107", 2)
    second = channel.channel_with(first, REPO, "159.0.8154.58", 1)
    third = channel.channel_with(second, REPO, "158.0.8127.107", 3)
    names = [url.rsplit("/", 2)[-2] for url in third["manifests"]]
    assert names == ["engine-159.0.8154.58-lb1", "engine-158.0.8127.107-lb3", "engine-158.0.8127.107-lb2"]
    assert third["format"] == "lbe/1"


def test_a_release_listed_again_is_listed_once():
    first = channel.channel_with(None, REPO, "159.0.8154.58", 1)
    assert channel.channel_with(first, REPO, "159.0.8154.58", 1) == first


def test_the_channel_keeps_what_the_service_reads():
    listed = None
    for build in range(1, channel.MAX_MANIFESTS + 10):
        listed = channel.channel_with(listed, REPO, "159.0.8154.58", build)
    assert len(listed["manifests"]) == channel.MAX_MANIFESTS
    assert listed["manifests"][0].endswith(f"lb{channel.MAX_MANIFESTS + 9}.json")


def test_a_release_taken_back_stays_listed_and_is_named_with_its_reason():
    listed = channel.channel_with(None, REPO, "159.0.8154.58", 1)
    back = channel.channel_without(listed, "159.0.8154.58", 1, "Sites could tell it from Chrome.")
    assert back["manifests"] == listed["manifests"]
    entry = {"version": "159.0.8154.58", "build": 1, "reason": "Sites could tell it from Chrome."}
    assert back["withdrawn"] == [entry]
    assert channel.channel_without(back, "159.0.8154.58", 1, "Said better.")["withdrawn"] == [
        {**entry, "reason": "Said better."}]
    # The next release does not bring it back.
    assert channel.channel_with(back, REPO, "159.0.8154.113", 1)["withdrawn"] == [entry]


def test_only_a_listed_release_is_taken_back():
    with pytest.raises(SystemExit, match="lists no engine-159.0.8154.58-lb2"):
        channel.channel_without(channel.channel_with(None, REPO, "159.0.8154.58", 1), "159.0.8154.58", 2, "x")


def test_urls_point_at_the_release_download_of_the_repository():
    assert channel.asset_base(REPO, "159.0.8154.58", 3) == \
        "https://github.com/owner/lb/releases/download/engine-159.0.8154.58-lb3"
    assert channel.channel_url(REPO) == "https://github.com/owner/lb/releases/download/engine-channel/channel.json"


def make_engine(root, patch="x\n"):
    (root / "patches").mkdir(parents=True)
    (root / "patches" / "a.patch").write_bytes(patch.encode())
    (root / "CHROMIUM_VERSION").write_bytes(b"159.0.8154.58\n")
    for name in ("UNGOOGLED_COMMIT", "UNGOOGLED_WINDOWS_COMMIT", "profile-files.json"):
        (root / name).write_bytes(b"1\n")
    for name in ("src", "build/gn_args"):
        (root / name).mkdir(parents=True)
        (root / name / "f").write_bytes(b"1\n")
    return root


def test_the_inputs_hash_of_the_real_engine_folder_reads_every_input():
    assert len(channel.inputs_hash(ENGINE)) == 64


def test_the_inputs_hash_follows_the_engine_files_but_not_line_endings(tmp_path):
    first = channel.inputs_hash(make_engine(tmp_path / "one"))
    assert channel.inputs_hash(make_engine(tmp_path / "two", patch="x\r\n")) == first
    assert channel.inputs_hash(make_engine(tmp_path / "three", patch="y\n")) != first


def test_the_hash_is_read_back_from_the_release_notes():
    digest = "ab" * 32
    assert channel.inputs_in(f"Engine 159\n\n{channel.INPUTS_LABEL} {digest}\n") == digest
    assert channel.inputs_in("Engine 159\nno hash here") is None
