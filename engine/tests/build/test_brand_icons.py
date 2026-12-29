"""The icons of the brand take the place of Chromium's, and give it back."""

from __future__ import annotations

import pytest
from apply_series import apply_series
from brand_icons import FILES, brand_icons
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


def test_the_brand_has_every_icon_of_the_list():
    icons = brand_icons()
    if not icons:
        pytest.skip("a copy without brand/")
    assert set(icons) == set(FILES) and len(FILES) == len(set(FILES))
