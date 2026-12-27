"""frame_check.py: Chrome's windows pass, a frame inside a maximised window and a lost maximised state do not."""

import copy

import frame_check as check

SIZE = (1920, 1080, 1)
WINDOW = {"outer": [1920, 1032], "inner": [1920, 945], "at": [0, 0], "screen": [1920, 1080], "avail": [1920, 1032],
          "dpr": 1, "fullscreen": False, "click": None}
MAXIMISED = {"window": WINDOW,
             "fullscreen": {**WINDOW, "outer": [1904, 1064], "inner": [1920, 1080], "at": [8, 8],
                            "fullscreen": True},
             "after": {**WINDOW, "click": [0, 87]}}


def test_a_window_of_chrome_passes():
    assert check.maximised_failures(SIZE, MAXIMISED) == []
    normal = {**WINDOW, "outer": [900, 500], "inner": [884, 405], "at": [20, 10]}
    assert check.window_failures(SIZE, {"window": normal}) == []


def test_a_frame_inside_a_maximised_window_fails():
    seen = copy.deepcopy(MAXIMISED)
    seen["window"]["inner"] = seen["after"]["inner"] = [1904, 929]
    failed = check.maximised_failures(SIZE, seen)
    assert [name.split(": ")[1] for name in failed] == ["no frame at the sides", "tabs and toolbar", "the pointer"]


def test_a_window_that_stays_small_after_fullscreen_fails():
    seen = copy.deepcopy(MAXIMISED)
    seen["after"]["outer"] = [900, 500]
    assert check.maximised_failures(SIZE, seen) == ["1920x1080@1: maximised again"]


def test_a_fullscreen_window_as_large_as_the_screen_fails():
    seen = copy.deepcopy(MAXIMISED)
    seen["fullscreen"].update(outer=[1920, 1080], at=[0, 0])
    assert check.maximised_failures(SIZE, seen) == ["1920x1080@1: the outer size in fullscreen"]


def test_half_a_pixel_moves_the_place_and_not_the_size():
    assert check.fullscreen_window((1280, 800, 2)) == ([7, 7], [1268, 788])
    assert check.fullscreen_window((1536, 864, 1.25)) == ([7, 7], [1522, 850])


def test_every_screen_has_a_measured_frame():
    assert {scale for _, _, scale in check.SCREENS} == set(check.FRAMES) == set(check.FRAME_PIXELS)
    assert check.model_of(1920, 1080, 1, None)["device"]["window"]["maximized"]
