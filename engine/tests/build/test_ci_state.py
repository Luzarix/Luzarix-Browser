"""The state of an unfinished build survives pack and unpack: file contents, empty files and nested folders."""

from __future__ import annotations

import os

import pytest

import ci_state
import common


@pytest.fixture
def sevenzip():
    try:
        return ci_state.seven_zip()
    except SystemExit:
        pytest.skip("7-Zip is not available")


def make_tree(root):
    version = common.Pins.read().chromium
    src, state = root / version / "src", root / version / "state"
    (src / "out" / "official" / "obj").mkdir(parents=True)
    state.mkdir(parents=True)
    (src / "out" / "official" / "obj" / "a.obj").write_bytes(bytes(range(256)) * 40)
    (src / "BUILD.gn").write_bytes(b"x = 1\n")
    (src / "empty.txt").write_bytes(b"")
    (state / "apply-state.json").write_bytes(b'{"base": true}\n')
    return version


def test_a_packed_tree_comes_back_the_same(tmp_path, sevenzip):
    version = make_tree(tmp_path / "first")
    parts = ci_state.pack(str(tmp_path / "first"), tmp_path / "volumes")
    assert parts and parts[0].name == "state.zip.001"
    ci_state.unpack(str(tmp_path / "second"), tmp_path / "volumes")
    for relative in ("src/out/official/obj/a.obj", "src/BUILD.gn", "src/empty.txt", "state/apply-state.json"):
        first = (tmp_path / "first" / version / relative).read_bytes()
        assert (tmp_path / "second" / version / relative).read_bytes() == first


def test_packing_again_replaces_the_earlier_volumes(tmp_path, sevenzip):
    make_tree(tmp_path / "root")
    ci_state.pack(str(tmp_path / "root"), tmp_path / "volumes")
    (tmp_path / "volumes" / "state.zip.009").write_bytes(b"left over")
    ci_state.pack(str(tmp_path / "root"), tmp_path / "volumes")
    assert [p.name for p in ci_state.volumes(tmp_path / "volumes")] == ["state.zip.001"]


def test_nothing_to_unpack_is_an_error(tmp_path):
    with pytest.raises(SystemExit, match="no state.zip volumes"):
        ci_state.unpack(str(tmp_path / "root"), tmp_path / "empty")


def test_file_times_keep_their_full_precision(tmp_path, sevenzip):
    version = make_tree(tmp_path / "first")
    for relative, stamp in (("src/BUILD.gn", 1_700_000_001.123456), ("src/out/official/obj/a.obj", 1_700_000_003.5)):
        os.utime(tmp_path / "first" / version / relative, (stamp, stamp))
    ci_state.pack(str(tmp_path / "first"), tmp_path / "volumes")
    ci_state.unpack(str(tmp_path / "second"), tmp_path / "volumes")
    for relative in ("src/BUILD.gn", "src/out/official/obj/a.obj"):
        before = (tmp_path / "first" / version / relative).stat().st_mtime_ns
        after = (tmp_path / "second" / version / relative).stat().st_mtime_ns
        assert abs(before - after) < 1_000_000, (relative, before, after)
