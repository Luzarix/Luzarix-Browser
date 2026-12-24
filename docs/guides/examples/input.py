"""Input: pointer, keys, an input method, the wheel, drag, touch — and input without the natural movement."""

from luzarix_browser import Client

with Client.connect(client="guide/1.0", events=["profile.state"]) as browser:
    browser.profiles.create(meta={"name": "Hands"})
    browser.profiles.start(profile="Hands")
    browser.wait_event("profile.state", lambda p: p["status"] == "running", timeout=120)
    browser.pages.open(profile="Hands", url="https://example.com/login")

    # Natural by default: the pointer travels to the point, typing has a rhythm. Points are CSS pixels of the viewport.
    browser.input.mouse(profile="Hands", event={"action": "click", "x": 800, "y": 288})
    browser.input.text(profile="Hands", text="ann@example.com")

    # Keys by physical code (the profile's layout decides the character) or by the value they give.
    browser.input.key(profile="Hands", event={"action": "press", "code": "Tab"})
    browser.input.key(profile="Hands", event={"action": "press", "code": "KeyA", "modifiers": ["control"]})
    browser.input.key(profile="Hands", event={"action": "press", "key": "Enter"})

    # An input method: each press changes the composition, the last one commits text.
    browser.input.key(profile="Hands", event={"action": "press", "code": "KeyN", "ime": {"composition": "に"}})
    browser.input.key(profile="Hands", event={"action": "press", "code": "Enter", "ime": {"commit": "日本"}})

    browser.input.wheel(profile="Hands", event={"x": 800, "y": 400, "delta_y": 600})
    browser.input.drag(profile="Hands", **{"from": {"x": 630, "y": 510}, "to": {"x": 900, "y": 510}})

    # A finger (for profiles whose device model has touch points).
    for action in ("start", "end"):
        browser.input.touch(profile="Hands", event={"action": action, "points": [{"id": 1, "x": 800, "y": 462}]})

    # Direct: no movement before the press, the text in one piece.
    browser.input.mouse(profile="Hands", raw=True, event={"action": "click", "x": 628, "y": 398})
    browser.input.text(profile="Hands", text="pasted at once", humanize=False)

    # A timed list the engine plays by itself.
    played = browser.input.schedule(profile="Hands", events=[
        {"at_ms": 0, "event": {"kind": "mouse", "action": "down", "x": 800, "y": 462}},
        {"at_ms": 80, "event": {"kind": "mouse", "action": "up", "x": 800, "y": 462}},
    ])
    print("played:", played["played"], "events in", played["duration_ms"], "ms")

    browser.profiles.stop(profile="Hands")
    browser.profiles.delete(profile="Hands")
