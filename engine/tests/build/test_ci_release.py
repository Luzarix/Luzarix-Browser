"""What an engine needs before it is released: the right key, and comparisons whose findings are answered."""

from __future__ import annotations

import base64
import json

import pytest

import ci_channel as channel
import ci_release
import signing
from common import ENGINE, Pins


@pytest.fixture
def seed():
    return bytes(range(32))


def set_key(monkeypatch, seed, public=None):
    monkeypatch.setenv(ci_release.SEED_VARIABLE, base64.b64encode(seed).decode())
    wanted = ci_release.public_key_of(seed) if public is None else public
    monkeypatch.setenv(ci_release.PUBLIC_VARIABLE, base64.b64encode(wanted).decode())


def test_the_signed_manifest_verifies_with_the_published_key(monkeypatch, seed):
    set_key(monkeypatch, seed)
    key, public = ci_release.release_seed()
    built = {"format": "lbe/1", "version": "159.0.8154.58", "build": 1, "released_at": "2020-01-01T00:00:00Z",
             "signature": signing.UNSIGNED}
    signed = ci_release.signed(ci_release.released_now(built, "quick"), key)
    assert signing.verify(signed, public) and signed["pace"] == "quick"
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


def test_what_passed_is_noted_for_the_release(tmp_path):
    compared(tmp_path, sources=["api:Screen:1"])
    ci_release.main(["passed", "--package-run", "77", "--commit", "c0de", "--fingerprint", str(tmp_path), "--out",
                     str(tmp_path / "engine-checked.json")])
    note = json.loads((tmp_path / "engine-checked.json").read_text(encoding="utf-8"))
    assert note == {"package_run": "77", "commit": "c0de", "version": Pins.read().chromium, "pace": "careful",
                    "inputs": channel.inputs_hash(ENGINE)}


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
