"""Row 12 expectations: a font is found with the model when the host has it and the model lists its file."""

from __future__ import annotations

import surfaces_fonts as fonts


def test_found_with_the_model_needs_the_host_and_the_listed_file():
    stock = {name: True for name in fonts.FAMILY_FILES} | {"Arial Narrow": False}
    found = fonts.expected_found(stock, fonts.FAMILY_FILES, ["arial", "Yu Gothic", "MS Gothic", "Sitka"])
    assert found["Arial"] and found["Yu Gothic UI"] and found["MS PGothic"] and found["Sitka Text"]
    assert not found["Cascadia Code"] and not found["Segoe UI Variable Display"] and not found["Arial Narrow"]


def test_local_names_follow_their_family():
    stock = {name: True for name in fonts.LOCAL_FILES}
    local = fonts.expected_found(stock, fonts.LOCAL_FILES, ["Arial"])
    assert local == {"Arial": True, "ArialMT": True, "Segoe UI": False, "Consolas": False, "Cascadia Code": False,
                     "Cascadia Mono": False, "Segoe Fluent Icons": False}
