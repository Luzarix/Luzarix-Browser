"""The Luzarix stage of apply: correct results, kept modification times, clear conflicts."""

from __future__ import annotations

import os

import pytest
from apply_series import PatchConflict, apply_series
from conftest import diff, write_series

OLD = 1_000_000_000 * 10**9  # 2001-09-09, in ns


def run(fake, patch_bin):
    return apply_series(fake["tree"], fake["patches"], fake["component"], fake["state"], patch_bin)


def age_everything(tree):
    for path in tree.rglob("*"):
        if path.is_file():
            os.utime(path, ns=(OLD, OLD))


def mtimes(tree):
    return {p.relative_to(tree).as_posix(): p.stat().st_mtime_ns for p in tree.rglob("*") if p.is_file()}


def test_series_and_component_are_applied(fake, patch_bin):
    write_series(fake["patches"], {
        "one.patch": diff("a.txt", ["alpha"], ["alpha", "hook"]),
        "two.patch": diff("dir/b.txt", ["beta"], ["BETA"]) + diff("made.txt", [], ["created"]),
    })
    changed = run(fake, patch_bin)
    tree = fake["tree"]
    assert (tree / "a.txt").read_text() == "alpha\nhook\n"
    assert (tree / "dir" / "b.txt").read_text() == "BETA\n"
    assert (tree / "made.txt").read_text() == "created\n"
    assert (tree / "luzarix" / "core" / "x.h").read_text() == "// x\n"
    assert set(changed) == {"a.txt", "dir/b.txt", "made.txt", "luzarix/core/x.h"}


def test_unchanged_series_keeps_every_modification_time(fake, patch_bin):
    write_series(fake["patches"], {"one.patch": diff("a.txt", ["alpha"], ["alpha", "hook"])})
    run(fake, patch_bin)
    age_everything(fake["tree"])
    before = mtimes(fake["tree"])
    assert run(fake, patch_bin) == []
    assert mtimes(fake["tree"]) == before


def test_changing_one_patch_touches_only_its_files(fake, patch_bin):
    write_series(fake["patches"], {
        "one.patch": diff("a.txt", ["alpha"], ["alpha", "hook"]),
        "two.patch": diff("dir/b.txt", ["beta"], ["BETA"]),
    })
    run(fake, patch_bin)
    age_everything(fake["tree"])
    write_series(fake["patches"], {
        "one.patch": diff("a.txt", ["alpha"], ["alpha", "other hook"]),
        "two.patch": diff("dir/b.txt", ["beta"], ["BETA"]),
    })
    assert run(fake, patch_bin) == ["a.txt"]
    after = mtimes(fake["tree"])
    assert after["a.txt"] != OLD
    assert all(stamp == OLD for path, stamp in after.items() if path != "a.txt")


def test_dropped_patches_restore_the_original_files(fake, patch_bin):
    write_series(fake["patches"], {"two.patch": diff("dir/b.txt", ["beta"], ["BETA"]) + diff("made.txt", [], ["x"])})
    run(fake, patch_bin)
    write_series(fake["patches"], {})
    changed = run(fake, patch_bin)
    assert (fake["tree"] / "dir" / "b.txt").read_text() == "beta\n"
    assert not (fake["tree"] / "made.txt").exists()
    assert set(changed) == {"dir/b.txt", "made.txt"}


def test_a_conflict_fails_with_the_patch_name_and_changes_nothing(fake, patch_bin):
    write_series(fake["patches"], {
        "good.patch": diff("a.txt", ["alpha"], ["alpha", "hook"]),
        "stale.patch": diff("c.txt", ["something else"], ["new"]),
    })
    age_everything(fake["tree"])
    before = mtimes(fake["tree"])
    with pytest.raises(PatchConflict, match="stale.patch"):
        run(fake, patch_bin)
    assert mtimes(fake["tree"]) == before


def test_component_files_that_disappear_are_removed(fake, patch_bin):
    run(fake, patch_bin)
    (fake["component"] / "core" / "x.h").unlink()
    (fake["component"] / "core" / "y.h").write_text("// y\n", encoding="utf-8")
    changed = run(fake, patch_bin)
    assert set(changed) == {"luzarix/core/x.h", "luzarix/core/y.h"}
    assert not (fake["tree"] / "luzarix" / "core" / "x.h").exists()
