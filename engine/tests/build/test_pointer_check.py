import pointer_check
from pointer_check import EVERY_MS, HOLD_MS, PAUSE_MS, SCALE, STEPS, way


def seen(places):
    end, last = places[-1][0] + PAUSE_MS, way()[-1]
    return {"scale": SCALE, "places": places,
            "presses": [["pointerdown", end, *last], ["pointerup", end + HOLD_MS, *last]]}


def test_a_mouse_passes():
    assert pointer_check.failures(seen([[i * EVERY_MS, *pixel] for i, pixel in enumerate(way())])) == []


def test_two_places_at_one_moment_fail():
    places = [[i // 2 * 2 * EVERY_MS, *pixel] for i, pixel in enumerate(way())]
    assert pointer_check.failures(seen(places)) == ["places are 8 ms apart"]


def test_whole_css_pixels_fail():
    places = [[i * EVERY_MS, int(round(x / SCALE) * SCALE), y] for i, (x, y) in enumerate(way())]
    assert "every kind of pixel is met" in pointer_check.failures(seen(places))


def test_a_press_squeezed_by_a_busy_browser_fails():
    squeezed = seen([[i * EVERY_MS, *pixel] for i, pixel in enumerate(way())])
    squeezed["presses"][1][1] = squeezed["presses"][0][1] + 0.2
    assert pointer_check.failures(squeezed) == ["the press lasts as asked"]


def test_the_schedule_is_in_order_and_ends_with_the_click():
    events = pointer_check.schedule()
    assert len(events) == STEPS + 2 and [e["event"]["action"] for e in events[-2:]] == ["down", "up"]
    assert all(a["at_ms"] < b["at_ms"] for a, b in zip(events, events[1:]))
