"""The check of the browser's own windows in frames: what a good run is, what each fault is called."""

import copy
import json

import menus_check as check
import menus_extension as added
from ring_picture import RingPicture

SEEN = {
    "before the menu": False, "the menu": True, "reloaded": 1, "after an entry": False, "the menu again": True,
    "after Escape": False, "the third menu": True, "after a press beside": False,
    "presses of the page": [[*check.MENU_AT]] * 3 + [[*check.BESIDE]],
    "before the suggestions": False, "the suggestions": True, "suggested": ["luzarix"], "after a suggestion": False,
    "before the find bar": False, "the find bar": True, "after the find bar": False,
    "before a dialog": False, "a dialog": True, "after a dialog": False,
    "the extension's popup": [1700, 80], "after a press on the page": None,
    "the extension said": ["ready", "open", "shown", "pressed"], "on the desktop": [],
}


def test_a_good_run_has_no_failures():
    assert check.failures(SEEN) == []


def test_each_fault_is_named():
    seen = copy.deepcopy(SEEN)
    seen["the menu"] = False
    seen["reloaded"] = 0
    # The press on the entry went to the page under the menu.
    seen["presses of the page"].insert(1, [*check.RELOAD_AT])
    seen["suggested"] = []
    seen["the find bar"] = False
    seen["after a dialog"] = True
    seen["the extension's popup"] = None
    del seen["after a press on the page"]
    seen["the extension said"] = ["ready", "open"]
    seen["on the desktop"] = [{"title": "menu"}]
    assert check.failures(seen) == [
        "the menu is in the frames", "an entry picked with the mouse does its work",
        "the page gets its own presses only", "a suggestion is taken with the mouse",
        "the extension's popup is in the frames", "it gets its own presses", "a press on the page closes it",
        "the find bar is in the frames while it is open", "a dialog is in the frames while it is open",
        "nothing on the desktop"]


def test_a_colour_is_found_by_its_middle():
    rows = [[[10, 90, 200]] * 8 for _ in range(8)]
    for y in range(2, 5):
        for x in range(3, 8):
            rows[y][x] = [198, 32, 90]
    pixels = b"".join(bytes([blue, green, red, 0]) for row in rows for red, green, blue in row)
    picture = RingPicture(8, 8, 32, pixels)
    assert check.middle_of(picture, added.EXTENSION_COLOUR, step=1) == (5, 3)
    assert check.middle_of(picture, [0, 0, 0], step=1) is None


def test_the_extension_is_whole(tmp_path):
    folder = added.write_extension(tmp_path / "extension")
    manifest = json.loads((folder / "manifest.json").read_text(encoding="utf-8"))
    assert (folder / manifest["action"]["default_popup"]).is_file()
    assert (folder / manifest["background"]["service_worker"]).is_file()
    assert "#c81e5a" in (folder / "popup.html").read_text(encoding="utf-8")
    assert [int("c81e5a"[at:at + 2], 16) for at in (0, 2, 4)] == added.EXTENSION_COLOUR
