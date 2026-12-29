"""The icons of the brand take the place of Chromium's, and give it back."""

from __future__ import annotations

import os
import struct

import pytest
from apply_series import apply_series
from brand_icons import CARRIED_BY, FILES, PROGRAM_ICON, brand_icons, check_programs, pictures, renew_programs
from conftest import diff, write_series


def run(fake, patch_bin, icons):
    return apply_series(fake["tree"], fake["patches"], fake["component"], fake["state"], patch_bin, icons=icons)


def test_icons_take_the_place_of_files_and_give_it_back(fake, patch_bin):
    write_series(fake["patches"], {"one.patch": diff("a.txt", ["alpha"], ["alpha", "hook"])})
    tree = fake["tree"]
    assert set(run(fake, patch_bin, {"dir/b.txt": b"\0icon"})) == {"a.txt", "dir/b.txt", "luzarix/core/x.h"}
    assert (tree / "dir" / "b.txt").read_bytes() == b"\0icon"
    assert run(fake, patch_bin, {"dir/b.txt": b"\0icon"}) == []
    assert run(fake, patch_bin, {"dir/b.txt": b"\0other"}) == ["dir/b.txt"]
    assert run(fake, patch_bin, None) == ["dir/b.txt"]
    assert (tree / "dir" / "b.txt").read_text() == "beta\n"


def test_an_icon_chromium_no_longer_has_stops_the_build(fake, patch_bin):
    write_series(fake["patches"], {"one.patch": diff("a.txt", ["alpha"], ["alpha", "hook"])})
    with pytest.raises(SystemExit, match=r"no gone\.icon"):
        run(fake, patch_bin, {"c.txt": b"icon", "gone.icon": b"icon"})
    assert (fake["tree"] / "a.txt").read_text() == "alpha\n" and (fake["tree"] / "c.txt").read_text() == "gamma\n"


def test_another_icon_compiles_the_programs_resources_again(tmp_path):
    tree, state = tmp_path / "src", tmp_path / "state"
    scripts = [tree / script for script in CARRIED_BY.values()]
    for script in scripts:
        script.parent.mkdir(parents=True, exist_ok=True)
        script.write_text("ICON", encoding="utf-8")

    def renewed(icons: dict[str, bytes]) -> bool:
        for script in scripts:
            os.utime(script, (1, 1))
        told = renew_programs(tree, state, icons)
        assert {script.stat().st_mtime > 1 for script in scripts} == {told}
        return told

    # A tree of a build from before the brand, or from before this was written down, has the old icon in its programs.
    steps = ({}, {PROGRAM_ICON: b"one"}, {PROGRAM_ICON: b"one"}, {PROGRAM_ICON: b"two"}, {}, {})
    assert [renewed(icons) for icons in steps] == [False, True, False, True, True, False]


def icon_of(*parts: bytes) -> bytes:
    start, table = 6 + 16 * len(parts), b""
    for part in parts:
        table += struct.pack("<BBBBHHII", 16, 16, 0, 0, 1, 32, len(part), start)
        start += len(part)
    return struct.pack("<HHH", 0, 1, len(parts)) + table + b"".join(parts)


def test_a_program_with_another_icon_is_not_packaged(tmp_path):
    ico = icon_of(b"small picture", b"large picture")
    assert pictures(ico) == [b"small picture", b"large picture"]
    for program in CARRIED_BY:
        (tmp_path / program).write_bytes(b"MZ..large picture..small picture..")
    check_programs(tmp_path, {PROGRAM_ICON: ico})
    (tmp_path / "chrome.dll").write_bytes(b"MZ..large picture..")
    with pytest.raises(SystemExit, match=r"chrome\.dll does not carry"):
        check_programs(tmp_path, {PROGRAM_ICON: ico})
    check_programs(tmp_path, {})


def test_the_brand_has_every_icon_of_the_list():
    icons = brand_icons()
    if not icons:
        pytest.skip("a copy without brand/")
    assert set(icons) == set(FILES) and len(FILES) == len(set(FILES))
