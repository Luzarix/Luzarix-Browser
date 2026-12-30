"""Build numbers, the engines on offer and the inputs hash of a release."""

from __future__ import annotations

import ci_channel as channel
import pytest
from common import ENGINE

REPO = "owner/lb"
SOURCE = {"commit": "c0de", "inputs": "ab" * 32}


def manifest(version: str, build: int = 1) -> dict:
    name = channel.package_name(version, build) + ".zip"
    return {"version": version, "build": build, "assets": [
        {"name": name, "kind": "engine", "url": f"https://example.invalid/{name}"},
        {"name": "profile-files-159.json", "kind": "file_map", "url": "https://example.invalid/profile-files-159.json"}]}


def test_the_next_build_follows_the_highest_one_of_the_same_version():
    names = [f"{channel.package_name(version, build)}{suffix}.zip" for version, build, suffix in (
        ("159.0.8154.58", 1, ""), ("159.0.8154.58", 10, ""), ("159.0.8154.58", 11, "-symbols"), ("158.0.8127.107", 7, ""))]
    assert channel.next_build("159.0.8154.58", [*names, "updates.json"]) == 11
    assert channel.next_build("159.0.8154.113", names) == 1


def test_the_newest_engine_goes_first():
    listed = None
    for version, build in (("158.0.8127.107", 2), ("159.0.8154.58", 1), ("158.0.8127.107", 3)):
        listed = channel.engine_with(listed, manifest(version, build), SOURCE)
    assert [channel.key(one)[2:] for one in listed["manifests"]] == [(8154, 58, 1), (8127, 107, 3), (8127, 107, 2)]
    assert (listed["format"], listed["source"], channel.newest(listed)) == ("lbe/1", SOURCE, listed["manifests"][0])
    assert channel.newest(None) is None


def test_an_engine_is_released_once():
    listed = channel.engine_with(None, manifest("159.0.8154.58"), SOURCE)
    with pytest.raises(SystemExit, match="159.0.8154.58-lb1 was released before"):
        channel.engine_with(listed, manifest("159.0.8154.58"), SOURCE)


def test_only_the_newest_engines_stay_on_offer():
    listed = None
    for build in range(1, channel.MAX_MANIFESTS + 4):
        listed = channel.engine_with(listed, manifest("159.0.8154.58", build), SOURCE)
    assert len(listed["manifests"]) == channel.MAX_MANIFESTS
    assert listed["manifests"][0]["build"] == channel.MAX_MANIFESTS + 3


def test_an_engine_taken_back_stays_listed_and_is_named_with_its_reason():
    listed = channel.engine_with(None, manifest("159.0.8154.58"), SOURCE)
    back = channel.engine_without(listed, "159.0.8154.58", 1, "Sites could tell it from Chrome.")
    assert back["manifests"] == listed["manifests"]
    entry = {"version": "159.0.8154.58", "build": 1, "reason": "Sites could tell it from Chrome."}
    assert back["withdrawn"] == [entry]
    assert channel.engine_without(back, "159.0.8154.58", 1, "Said better.")["withdrawn"] == [
        {**entry, "reason": "Said better."}]
    # The next release does not bring it back.
    assert channel.engine_with(back, manifest("159.0.8154.113"), SOURCE)["withdrawn"] == [entry]


def test_only_a_listed_engine_is_taken_back():
    with pytest.raises(SystemExit, match="no engine 159.0.8154.58-lb2 is on offer"):
        channel.engine_without(channel.engine_with(None, manifest("159.0.8154.58"), SOURCE), "159.0.8154.58", 2, "x")


def test_a_manifest_follows_its_files_and_forgets_those_that_are_gone():
    one = manifest("159.0.8154.58")
    name = one["assets"][0]["name"]
    moved = channel.placed(one, {name: "https://example.invalid/moved.zip"})
    assert [asset["url"] for asset in moved["assets"]] == ["https://example.invalid/moved.zip"]
    assert channel.placed(one, {asset["name"]: asset["url"] for asset in one["assets"]}) == one
    assert channel.placed(one, {"profile-files-159.json": "x"}) is None


def test_urls_point_at_the_release_of_the_version_and_at_the_latest_one():
    assert channel.asset_base(REPO, "0.1.1") == "https://github.com/owner/lb/releases/download/v0.1.1"
    assert channel.updates_url(REPO) == "https://github.com/owner/lb/releases/latest/download/updates.json"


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


def test_the_inputs_hash_follows_the_icons_of_the_brand(tmp_path):
    engine = make_engine(tmp_path / "engine")
    hashes = {channel.inputs_hash(engine)}
    icon = tmp_path / channel.ICONS / "chromium.ico"
    icon.parent.mkdir(parents=True)
    for content in (b"one", b"other"):
        icon.write_bytes(content)
        hashes.add(channel.inputs_hash(engine))
    assert len(hashes) == 3
