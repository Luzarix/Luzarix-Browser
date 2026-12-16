"""The build cache: used only for the same pins and only when whole; replaced without a moment of a half-written one."""

from __future__ import annotations

import json
from pathlib import Path

import pytest

import ci_cache
from common import Pins

PINS = Pins("159.0.8154.58", "u" * 40, "w" * 40)


class Release:
    """A fake `gh` over one release: assets by name with their bytes; records the calls."""

    def __init__(self, assets=None, exists=True):
        self.assets = dict(assets or {})
        self.exists = exists
        self.calls = []
        self.failures = 0   # how many uploads or downloads fail before one works

    def __call__(self, *arguments, check=True):
        self.calls.append(arguments)
        verb = arguments[1] if len(arguments) > 1 else ""
        reply = type("Done", (), {"returncode": 0, "stdout": ""})()
        if verb == "view":
            if not self.exists:
                reply.returncode = 1
            else:
                names = [{"name": n, "size": len(b)} for n, b in self.assets.items()]
                reply.stdout = json.dumps({"assets": names})
        elif verb == "create":
            self.exists = True
        elif verb == "delete-asset":
            self.assets.pop(arguments[3], None)
        elif verb == "upload":
            if self.failures:
                self.failures -= 1
                raise RuntimeError("the connection broke")
            path = Path(arguments[3])
            self.assets[path.name] = path.read_bytes()
        elif verb == "download":
            if self.failures:
                self.failures -= 1
                raise RuntimeError("the connection broke")
            self.download(arguments)
        return reply

    def download(self, arguments):
        pattern, folder = arguments[arguments.index("--pattern") + 1], Path(arguments[arguments.index("--dir") + 1])
        folder.mkdir(parents=True, exist_ok=True)
        for name, data in self.assets.items():
            if (pattern == name) or (pattern.endswith("*") and name.startswith(pattern[:-1])):
                (folder / name).write_bytes(data)


def volumes(tmp_path, count=2):
    folder = tmp_path / "volumes"
    folder.mkdir()
    for number in range(1, count + 1):
        (folder / f"state.zip.{number:03d}").write_bytes(bytes([number]) * (100 * number))
    return folder


def published(tmp_path, pins=PINS):
    release = Release()
    ci_cache.publish("o/r", volumes(tmp_path), "abcdef1234567", pins, release)
    return release


def test_a_published_cache_is_found_and_comes_back_whole(tmp_path):
    release = published(tmp_path)
    out = tmp_path / "in"
    assert ci_cache.fetch("o/r", out, PINS, release) is True
    assert sorted(p.name for p in out.iterdir()) == ["state.zip.001", "state.zip.002"]
    assert (out / "state.zip.002").read_bytes() == bytes([2]) * 200


def test_a_cache_of_another_chromium_is_not_used(tmp_path):
    release = published(tmp_path)
    assert ci_cache.fetch("o/r", tmp_path / "in", Pins("160.0.1.1", "u" * 40, "w" * 40), release) is False
    assert not (tmp_path / "in").exists()


def test_a_cache_of_other_ungoogled_layers_is_not_used(tmp_path):
    release = published(tmp_path)
    assert ci_cache.fetch("o/r", tmp_path / "in", Pins(PINS.chromium, "x" * 40, PINS.ungoogled_windows), release) is False


def test_without_the_release_there_is_no_cache(tmp_path):
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, Release(exists=False)) is False


def test_a_cache_without_its_list_is_a_cache_being_replaced(tmp_path):
    release = published(tmp_path)
    del release.assets[ci_cache.MANIFEST]
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, release) is False


def test_a_cache_missing_a_volume_is_incomplete(tmp_path):
    release = published(tmp_path)
    del release.assets["state.zip.002"]
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, release) is False


def test_a_fresh_cache_replaces_the_old_one_and_writes_its_list_last(tmp_path):
    release = Release({"state.zip.001": b"old", "state.zip.009": b"old", ci_cache.MANIFEST: b"{}"})
    ci_cache.publish("o/r", volumes(tmp_path), "abc", PINS, release)
    assert sorted(release.assets) == [ci_cache.MANIFEST, "state.zip.001", "state.zip.002"]
    verbs = [(c[1], Path(c[3]).name if c[1] == "upload" else c[3]) for c in release.calls if c[1] in ("delete-asset", "upload")]
    assert verbs[0] == ("delete-asset", ci_cache.MANIFEST), "the old list goes first"
    assert verbs[-1] == ("upload", ci_cache.MANIFEST), "the new list comes last"


def test_the_release_is_made_when_there_is_none(tmp_path):
    release = Release(exists=False)
    ci_cache.publish("o/r", volumes(tmp_path), "abc", PINS, release)
    assert any(call[1] == "create" for call in release.calls)


def test_a_transfer_that_breaks_is_tried_again(tmp_path):
    release = Release()
    release.failures = 2
    ci_cache.publish("o/r", volumes(tmp_path), "abc", PINS, release)
    assert "state.zip.001" in release.assets


def test_a_transfer_that_always_breaks_is_an_error(tmp_path):
    release = Release()
    release.failures = 99
    with pytest.raises(SystemExit, match="failed 3 times"):
        ci_cache.publish("o/r", volumes(tmp_path), "abc", PINS, release)


def test_publishing_nothing_is_an_error(tmp_path):
    (tmp_path / "empty").mkdir()
    with pytest.raises(SystemExit, match="no state.zip volumes"):
        ci_cache.publish("o/r", tmp_path / "empty", "abc", PINS, Release())
