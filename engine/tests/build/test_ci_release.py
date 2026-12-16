"""Signing of a release manifest by the key of the pipeline: the right key signs, a wrong one stops the release."""

from __future__ import annotations

import base64
import json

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
                                "signature": signing.UNSIGNED}), encoding="utf-8")
    return path


def set_key(monkeypatch, seed, public=None):
    monkeypatch.setenv(ci_release.SEED_VARIABLE, base64.b64encode(seed).decode())
    wanted = ci_release.public_key_of(seed) if public is None else public
    monkeypatch.setenv(ci_release.PUBLIC_VARIABLE, base64.b64encode(wanted).decode())


def test_the_signed_manifest_verifies_with_the_published_key(monkeypatch, seed, manifest_file):
    set_key(monkeypatch, seed)
    key, public = ci_release.release_seed()
    signed = ci_release.sign_manifest(manifest_file, key, public)
    assert signing.verify(json.loads(manifest_file.read_text(encoding="utf-8")), public)
    assert signed["signature"]["public_key"] == base64.b64encode(public).decode()


def test_a_secret_that_is_not_the_published_key_publishes_nothing(monkeypatch, seed):
    set_key(monkeypatch, seed, public=ci_release.public_key_of(bytes(reversed(range(32)))))
    with pytest.raises(SystemExit, match="is not the key named by"):
        ci_release.release_seed()


def test_without_a_key_the_run_says_what_to_set(monkeypatch):
    monkeypatch.delenv(ci_release.SEED_VARIABLE, raising=False)
    monkeypatch.delenv(ci_release.PUBLIC_VARIABLE, raising=False)
    with pytest.raises(SystemExit, match="LB_RELEASE_SEED"):
        ci_release.release_seed()
