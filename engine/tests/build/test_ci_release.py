"""Signing of a release manifest by the key of the pipeline: the right key signs, a wrong one stops the release."""

from __future__ import annotations

import base64
import json
import subprocess

import pytest

import ci_release
import signing


@pytest.fixture
def seed():
    return bytes(range(32))


@pytest.fixture
def manifest_file(tmp_path):
    path = tmp_path / "engine-159.0.8154.58-lb1.json"
    path.write_text(json.dumps({"format": "lbe/1", "version": "159.0.8154.58", "build": 1, "assets": [],
                                "released_at": "2020-01-01T00:00:00Z", "signature": signing.UNSIGNED}),
                    encoding="utf-8")
    return path


def set_key(monkeypatch, seed, public=None):
    monkeypatch.setenv(ci_release.SEED_VARIABLE, base64.b64encode(seed).decode())
    wanted = ci_release.public_key_of(seed) if public is None else public
    monkeypatch.setenv(ci_release.PUBLIC_VARIABLE, base64.b64encode(wanted).decode())


def test_the_signed_manifest_verifies_with_the_published_key(monkeypatch, seed, manifest_file):
    set_key(monkeypatch, seed)
    key, public = ci_release.release_seed()
    signed = ci_release.sign_manifest(manifest_file, "quick", key, public)
    assert signing.verify(json.loads(manifest_file.read_text(encoding="utf-8")), public)
    assert signed["signature"]["public_key"] == base64.b64encode(public).decode() and signed["pace"] == "quick"
    assert signed["released_at"] > "2026"   # when it comes out, not when it was built


def test_a_secret_that_is_not_the_published_key_publishes_nothing(monkeypatch, seed):
    set_key(monkeypatch, seed, public=ci_release.public_key_of(bytes(reversed(range(32)))))
    with pytest.raises(SystemExit, match="is not the key named by"):
        ci_release.release_seed()


def test_without_a_key_the_run_says_what_to_set(monkeypatch):
    monkeypatch.delenv(ci_release.SEED_VARIABLE, raising=False)
    monkeypatch.delenv(ci_release.PUBLIC_VARIABLE, raising=False)
    with pytest.raises(SystemExit, match="LB_RELEASE_SEED"):
        ci_release.release_seed()


def test_the_release_names_the_commit_and_comes_before_the_channel(monkeypatch, seed, manifest_file, tmp_path):
    asked, package = [], tmp_path / "package"
    package.mkdir()
    (package / "engine-159.0.8154.113-lb1.json").write_bytes(manifest_file.read_bytes())
    (package / "engine.zip").write_bytes(b"PK")

    def gh(*arguments, check=True):
        asked.append(arguments)
        return subprocess.CompletedProcess(arguments, 1 if arguments[1] == "view" else 0)

    monkeypatch.setattr(ci_release, "gh", gh)
    set_key(monkeypatch, seed)
    compared(tmp_path, sources=["api:Screen:1"])
    assert ci_release.publish(package, "owner/name", "c0de", tmp_path, None) == "engine-159.0.8154.113-lb1"
    signed = json.loads((package / "engine-159.0.8154.113-lb1.json").read_text(encoding="utf-8"))
    assert signed["pace"] == "careful"
    _, release, _, channel = asked
    assert release[:3] == ("release", "create", "engine-159.0.8154.113-lb1")
    assert release[release.index("--target") + 1] == "c0de"
    assert str(package / "engine.zip") in release and "--latest=false" in release
    assert channel[:3] == ("release", "create", "engine-channel")


def test_a_channel_that_cannot_be_read_stops_the_run_before_anything_is_out(monkeypatch, seed, tmp_path):
    asked = []

    def gh(*arguments, check=True):
        asked.append(arguments[1])
        return subprocess.CompletedProcess(arguments, 1 if arguments[1] == "download" else 0)

    monkeypatch.setattr(ci_release, "gh", gh)
    set_key(monkeypatch, seed)
    compared(tmp_path)
    with pytest.raises(SystemExit, match="could not be read: nothing is changed"):
        ci_release.publish(tmp_path, "owner/name", "c0de", tmp_path, None)
    with pytest.raises(SystemExit, match="nothing is changed"):
        ci_release.withdraw("owner/name", "159.0.8154.113", 1, "Recognised.")
    assert set(asked) == {"view", "download"}


def compared(folder, sources=(), behaviour=(), held=()):
    for name, found in (("sources", sources), ("behaviour", behaviour)):
        outcome = {"title": name, "open": [one for one in found if one in held],
                   "findings": [{"id": one} for one in found]}
        (folder / f"{name}.json").write_text(json.dumps(outcome), encoding="utf-8")


def test_an_engine_without_findings_goes_out_faster_than_one_with_answered_ones(tmp_path):
    compared(tmp_path)
    assert ci_release.pace_of(tmp_path) == "quick"
    compared(tmp_path, behaviour=["moved:webgl:1"])
    assert ci_release.pace_of(tmp_path) == "careful"


def test_a_finding_without_an_answer_or_a_missing_comparison_publishes_nothing(tmp_path):
    with pytest.raises(SystemExit, match="lacks a comparison"):
        ci_release.pace_of(tmp_path)
    compared(tmp_path, sources=["api:Screen:1"], behaviour=["moved:webgl:1"], held=["moved:webgl:1"])
    with pytest.raises(SystemExit, match="1 findings have no answer: moved:webgl:1"):
        ci_release.pace_of(tmp_path)
