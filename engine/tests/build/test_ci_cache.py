"""The build cache: an artifact named after the pins it is good for; found only for the same pins; older ones pruned."""

from __future__ import annotations

import json

import pytest

import ci_cache
from common import Pins

PINS = Pins("159.0.8154.58", "u" * 40, "w" * 40)
NAME = ci_cache.cache_name(PINS)


class Artifacts:
    """A fake `gh` over the artifacts of a repository; records the calls."""

    def __init__(self, items, files=None):
        self.items = items
        self.files = files if files is not None else {"state.zip.001": b"x" * 10, "state.zip.002": b"y" * 20}
        self.calls = []
        self.failures = 0

    def __call__(self, *arguments, check=True):
        self.calls.append(arguments)
        reply = type("Done", (), {"returncode": 0, "stdout": ""})()
        if arguments[0] == "api" and "-X" not in arguments:
            wanted = arguments[1].split("name=")[1] if "name=" in arguments[1] else None
            listed = [i for i in self.items if wanted is None or i["name"] == wanted]
            reply.stdout = json.dumps({"artifacts": listed})
        elif arguments[0] == "api":
            self.items = [i for i in self.items if str(i["id"]) != arguments[-1].rsplit("/", 1)[1]]
        elif arguments[:2] == ("run", "download"):
            if self.failures:
                self.failures -= 1
                raise RuntimeError("the connection broke")
            folder = __import__("pathlib").Path(arguments[arguments.index("-D") + 1])
            folder.mkdir(parents=True, exist_ok=True)
            for name, data in self.files.items():
                (folder / name).write_bytes(data)
        return reply


def item(identifier, name, run, created="2026-12-16T10:00:00Z", expired=False):
    return {"id": identifier, "name": name, "workflow_run": {"id": run}, "created_at": created, "expired": expired}


def test_the_name_says_which_pins_the_cache_is_good_for():
    assert NAME == "build-cache-159.0.8154.58-uuuuuuuu-wwwwwwww"
    assert ci_cache.cache_name(Pins("160.0.1.1", "u" * 40, "w" * 40)) != NAME
    assert ci_cache.cache_name(Pins(PINS.chromium, "x" * 40, "w" * 40)) != NAME


def test_a_cache_for_the_same_pins_comes_back_whole(tmp_path):
    gh = Artifacts([item(1, NAME, 500)])
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, gh) is True
    assert sorted(p.name for p in (tmp_path / "in").iterdir()) == ["state.zip.001", "state.zip.002"]
    assert ("run", "download", "500", "--repo", "o/r", "-n", NAME, "-D", str(tmp_path / "in")) in gh.calls


def test_the_newest_cache_of_the_name_is_taken(tmp_path):
    gh = Artifacts([item(1, NAME, 400, "2026-12-10T10:00:00Z"), item(2, NAME, 500, "2026-12-16T10:00:00Z")])
    ci_cache.fetch("o/r", tmp_path / "in", PINS, gh)
    assert any(call[:3] == ("run", "download", "500") for call in gh.calls)


def test_a_cache_of_other_pins_is_not_used(tmp_path):
    gh = Artifacts([item(1, "build-cache-160.0.1.1-uuuuuuuu-wwwwwwww", 500)])
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, gh) is False
    assert not any(call[:2] == ("run", "download") for call in gh.calls)


def test_an_expired_cache_is_not_used(tmp_path):
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, Artifacts([item(1, NAME, 500, expired=True)])) is False


def test_an_artifact_without_volumes_is_not_a_cache(tmp_path):
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, Artifacts([item(1, NAME, 500)], files={"other.txt": b"x"})) is False


def test_a_download_that_breaks_is_tried_again(tmp_path):
    gh = Artifacts([item(1, NAME, 500)])
    gh.failures = 2
    assert ci_cache.fetch("o/r", tmp_path / "in", PINS, gh) is True


def test_a_download_that_always_breaks_is_an_error(tmp_path):
    gh = Artifacts([item(1, NAME, 500)])
    gh.failures = 99
    with pytest.raises(SystemExit, match="failed 3 times"):
        ci_cache.fetch("o/r", tmp_path / "in", PINS, gh)


def test_pruning_keeps_the_cache_just_made_and_nothing_but_caches_goes():
    gh = Artifacts([item(1, NAME, 500), item(2, "build-cache-158.0.1.1-aaaaaaaa-bbbbbbbb", 300),
                    item(3, NAME, 400), item(4, "engine-package", 400), item(5, "engine-state", 450)])
    assert ci_cache.prune("o/r", 500, gh) == 2
    assert sorted(i["id"] for i in gh.items) == [1, 4, 5]
