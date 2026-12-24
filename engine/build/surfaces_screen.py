"""Rows 4, 23, 24 (WU-B2-08): what the screen, the window, the input class and the media features of a page must be for
a device model (the lbc/1 "model" object), and the checks of a run against them. Used by `surfaces_check.py`."""

from __future__ import annotations

from surfaces_run import results

# The contexts with a window: workers have no screen, matchMedia or maxTouchPoints.
WINDOWS = ["main", "iframe-same", "iframe-cross"]
# navigator.maxTouchPoints of Windows reports at most this many contacts (core::InputClassOf).
MAX_TOUCH_POINTS = 20
# The page values of a second model (surfaces_check gives them to its 4 GB model): a laptop with a touch screen and
# an HDR P3 display, a second screen, its own window and a light theme with more contrast.
TOUCH_LAPTOP = {
    "touch_points": 10,
    "screens": [{"width": 1536, "height": 864, "avail_width": 1536, "avail_height": 816, "dpr": 1.25, "color_depth": 30,
                 "refresh_hz": 60, "gamut": "p3", "hdr": True, "internal": True},
                {"width": 1920, "height": 1080, "left": 1536, "avail_width": 1920, "avail_height": 1080, "dpr": 1}],
    "window": {"width": 1200, "height": 760, "x": 40, "y": 20, "frame": "windows-10"},
    "theme": {"color_scheme": "light", "contrast": "more"},
}


def expected_screen(model: dict, context: str = "main") -> dict:
    """screen.* and the CSS device features of the model's primary screen (offscreen host). A cross-site frame is not
    told of a second screen: Chrome's `window-management` permissions policy allows it to the page's own origin."""
    screens = model["device"]["screens"]
    primary = screens[0]
    depth = primary.get("color_depth", 24)
    return {"width": primary["width"], "height": primary["height"], "avail_width": primary["avail_width"],
            "avail_height": primary["avail_height"],
            "avail_left": primary.get("left", 0) + primary.get("avail_left", 0),
            "avail_top": primary.get("top", 0) + primary.get("avail_top", 0),
            "color_depth": depth, "pixel_depth": depth, "dpr": primary["dpr"],
            "is_extended": len(screens) > 1 and context != "iframe-cross", "device_width": True, "device_height": True, "resolution": True, "color_bits": True}


def expected_window(model: dict) -> dict | None:
    """The outer bounds of a window the model places (not maximised); None leaves Chrome's placement."""
    window = model["device"].get("window")
    if not window or window.get("maximized"):
        return None
    return {"outer_width": window["width"], "outer_height": window["height"], "screen_x": window.get("x", 0),
            "screen_y": window.get("y", 0)}


def expected_touch(model: dict) -> dict:
    """The input class Chrome reports on a desktop with the model's touch screen (core::InputClassOf)."""
    points = min(max(model["device"].get("touch_points", 0), 0), MAX_TOUCH_POINTS)
    return {"max_touch_points": points, "pointer": "fine", "any_pointer": ["fine", "coarse"] if points else ["fine"],
            "hover": "hover", "any_hover": ["hover"], "touch_events": False}


def expected_media(model: dict) -> dict:
    """The media features of the model's theme and primary screen. inverted-colors and video-dynamic-range are not
    exposed by stable Chrome (null: neither value matches)."""
    theme = model["device"].get("theme") or {}
    primary = model["device"]["screens"][0]
    return {"color_scheme": theme.get("color_scheme", "light"),
            "reduced_motion": "reduce" if theme.get("reduced_motion") else "no-preference",
            "reduced_transparency": "no-preference",
            "contrast": theme.get("contrast", "no-preference"),
            "forced_colors": "active" if theme.get("forced_colors") else "none", "inverted_colors": None,
            "color_gamut": primary.get("gamut", "srgb"),
            "dynamic_range": "high" if primary.get("hdr") else "standard", "video_dynamic_range": None}


def window_inside(screen: dict) -> bool:
    """The window lies inside the available area of the screen it is on (the primary one here)."""
    left, top = screen.get("avail_left", 0), screen.get("avail_top", 0)
    return (screen.get("screen_x", -1) >= left and screen.get("screen_y", -1) >= top and
            screen["screen_x"] + screen.get("outer_width", 0) <= left + screen.get("avail_width", 0) and
            screen["screen_y"] + screen.get("outer_height", 0) <= top + screen.get("avail_height", 0))


def same(actual: dict | None, expected: dict) -> bool:
    return isinstance(actual, dict) and all(actual.get(key) == value for key, value in expected.items())


def check_page(checks, label: str, run_: dict, model: dict) -> None:
    """Screen, window, input class and media features of every window context against the model."""
    window = expected_window(model)
    touch, media = expected_touch(model), expected_media(model)
    outer = None
    for context in WINDOWS:
        res = results(run_, context)
        got = res.get("screen")
        checks.surface = "screen"
        checks.expect(f"{label}: {context} screen", same(got, expected_screen(model, context)), got)
        checks.expect(f"{label}: {context} window inside the available area", got and window_inside(got), got)
        if window is not None:
            checks.expect(f"{label}: {context} window of the model", same(got, window), got)
        if got:
            bounds = [got.get(key) for key in ("outer_width", "outer_height", "screen_x", "screen_y")]
            checks.expect(f"{label}: {context} window as in the main frame", outer in (None, bounds), bounds)
            outer = outer or bounds
        checks.surface = "touch"
        checks.expect(f"{label}: {context} touch and pointer", same(res.get("touch"), touch), res.get("touch"))
        checks.surface = "media_queries"
        checks.expect(f"{label}: {context} media features", same(res.get("media_queries"), media),
                      res.get("media_queries"))


def without_screen(res: dict) -> dict:
    """A context's results without the screen: the development variable carries no screen (an offscreen host takes
    its screens from contexts.open), so only the lbc/1 runs report the model's."""
    return {key: value for key, value in res.items() if key != "screen"}
