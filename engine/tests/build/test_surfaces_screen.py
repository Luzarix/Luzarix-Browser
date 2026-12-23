"""Rows 4, 19, 23-28 expectations: the screen, window, input class and media features of a model; Chrome's own
Network Information rounding and defaults."""

from __future__ import annotations

import copy
import json

import surfaces_check
import surfaces_native as native
import surfaces_screen as screen


def model_a() -> dict:
    return json.loads((surfaces_check.SURFACES / "models" / "windows10-gtx1650.json").read_text(encoding="utf-8"))


def laptop() -> dict:
    model = model_a()
    model["device"].update(copy.deepcopy(screen.TOUCH_LAPTOP))
    return model


class Checks:
    def __init__(self):
        self.items = []

    def expect(self, name, ok, detail=None):
        self.items.append((name, bool(ok)))


def test_screen_of_the_primary_display_and_extended_with_two():
    one, two = screen.expected_screen(model_a()), screen.expected_screen(laptop())
    assert (one["width"], one["avail_height"], one["is_extended"], one["dpr"]) == (1920, 1040, False, 1)
    assert (two["width"], two["color_depth"], two["is_extended"], two["dpr"]) == (1536, 30, True, 1.25)
    assert screen.expected_screen(laptop(), "iframe-same")["is_extended"] is True
    assert screen.expected_screen(laptop(), "iframe-cross")["is_extended"] is False


def test_window_only_when_the_model_places_it():
    assert screen.expected_window(model_a()) is None
    assert screen.expected_window(laptop()) == {"outer_width": 1200, "outer_height": 760, "screen_x": 40,
                                                "screen_y": 20}


def test_touch_screen_adds_the_coarse_pointer_and_keeps_the_mouse_primary():
    assert screen.expected_touch(model_a())["any_pointer"] == ["fine"]
    touch = screen.expected_touch(laptop())
    assert (touch["max_touch_points"], touch["pointer"], touch["any_pointer"]) == (10, "fine", ["fine", "coarse"])


def test_media_features_follow_theme_and_display():
    dark = screen.expected_media(model_a())
    assert (dark["color_scheme"], dark["reduced_motion"], dark["color_gamut"], dark["dynamic_range"]) == (
        "dark", "reduce", "srgb", "standard")
    light = screen.expected_media(laptop())
    assert (light["color_scheme"], light["contrast"], light["color_gamut"], light["dynamic_range"]) == (
        "light", "more", "p3", "high")
    assert light["inverted_colors"] is None and light["video_dynamic_range"] is None


def test_window_inside_the_available_area():
    area = {"avail_left": 0, "avail_top": 0, "avail_width": 1920, "avail_height": 1040}
    assert screen.window_inside({**area, "screen_x": 10, "screen_y": 10, "outer_width": 1280, "outer_height": 800})
    assert not screen.window_inside({**area, "screen_x": 800, "screen_y": 10, "outer_width": 1280,
                                     "outer_height": 800})


def test_check_page_passes_on_values_the_model_implies():
    model = laptop()
    rest = {"touch": screen.expected_touch(model), "media_queries": screen.expected_media(model)}
    pages = {context: {**screen.expected_screen(model, context), **screen.expected_window(model)}
             for context in screen.WINDOWS}
    run = {"reports": {context: {"results": {"screen": page, **rest}} for context, page in pages.items()}}
    checks = Checks()
    screen.check_page(checks, "laptop", run, model)
    assert checks.items and all(ok for _, ok in checks.items)


def test_screen_is_left_out_of_the_variable_comparison():
    assert screen.without_screen({"screen": {}, "touch": 1}) == {"touch": 1}


def test_network_information_rounded_as_chrome():
    good = {"effective_type": "4g", "rtt": 150, "downlink": 9.45, "save_data": False, "type": None,
            "downlink_max": None}
    assert native.network_information_ok(good)
    assert not native.network_information_ok({**good, "rtt": 120})
    assert not native.network_information_ok({**good, "downlink": 9.42})
    assert not native.network_information_ok({**good, "downlink": 12.0})
    assert not native.network_information_ok({**good, "type": "wifi"})
    assert not native.network_information_ok(None)


def test_chrome_values_pass_on_chrome_defaults():
    main = {"permissions": dict(native.CHROME_PERMISSIONS), "plugins": dict(native.CHROME_PLUGINS),
            "automation_signals": {"webdriver": False, "chrome_keys": list(native.CHROME_OBJECT_KEYS),
                                   "cdc_keys": []}}
    connection = {"effective_type": "4g", "rtt": 0, "downlink": 10, "save_data": False, "type": None,
                  "downlink_max": None}
    reports = {context: {"results": {"network_information": connection}} for context in native.CONTEXTS}
    reports["main"]["results"].update(main, chrome_defaults={"cookies": True, "storage_access": True, "pays": False})
    frame = {"cookies": True, "storage_access": True, "pays": None}
    reports["iframe-cross"]["results"] = {"network_information": connection, "chrome_defaults": frame}
    checks = Checks()
    native.check_chrome_values(checks, "model", {"reports": reports})
    assert checks.items and all(ok for _, ok in checks.items)
    frame["storage_access"] = False   # third-party cookies blocked, as ungoogled-chromium has it
    checks = Checks()
    native.check_chrome_values(checks, "model", {"reports": reports})
    assert [name for name, ok in checks.items if not ok] == ["model: another site's frame has its cookies"]
