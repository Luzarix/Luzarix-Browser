"""Pure parts of the window checks (spike A-01): signal flattening, the screen spec of a run, the driver's steps,
and the windows found by a session."""

from __future__ import annotations

import subprocess
import sys

import pytest

import input_check
import input_layouts
import input_methods
import offscreen_popups
import parity


def test_signals_flatten_like_the_parity_tool():
    out: dict = {}
    parity.flatten("screen", {"width": 1920, "orientation": "landscape-primary"}, out)
    parity.flatten("fonts", ["Arial", "Calibri"], out)
    parity.flatten("permissions", {"camera": {"state": "prompt"}}, out)
    assert out == {"screen.width": 1920, "screen.orientation": "landscape-primary", "fonts": ["Arial", "Calibri"],
                   "permissions.camera.state": "prompt"}


def test_the_screen_spec_repeats_what_the_visible_run_saw():
    signals = {"screen.width": 1920, "screen.height": 1080, "screen.availLeft": 0, "screen.availTop": 0,
               "screen.availWidth": 1920, "screen.availHeight": 1032, "screen.colorDepth": 24,
               "window.devicePixelRatio": 1}
    assert parity.screen_spec(signals) == ("{0,0 1920x1080 devicePixelRatio=1 colorDepth=24 workAreaLeft=0 "
                                           "workAreaTop=0 workAreaRight=0 workAreaBottom=48}")


def test_the_page_runs_the_collector_and_measures_the_frame_rate():
    page = parity.PAGE.decode()
    assert "lb-parity collector" in page and "requestAnimationFrame(tick)" in page
    assert page.count("<script>") == 1


def test_every_popup_scenario_opens_with_native_input_and_names_what_the_page_must_see():
    for name, (steps, wanted) in offscreen_popups.SCENARIOS.items():
        assert all(method in ("input.mouse", "input.key", "answer_dialog", "look") for method, _ in steps), name
        if name in ("select", "date"):
            assert wanted["type"] == "change" and steps[-1] == offscreen_popups.key("Enter"), name
    assert offscreen_popups.SCENARIOS["context"][0][0][1]["event"]["button"] == "right"


def test_input_latency_takes_the_first_handler_after_each_step():
    marks = [100.0, 200.0, 300.0]
    events = [{"t": 100.4}, {"t": 101.0}, {"t": 250.0}, {"t": 99.0}]
    # Step 3 has no event before the end: no sample.
    assert input_check.latencies(marks, events) == pytest.approx([0.4, 50.0])


def test_input_steps_type_in_both_layouts_and_commit_chinese_and_russian_text():
    assert set(input_check.EXPECTED) == {"en-US", "ru-RU", "fr-FR", "ja-JP", "values"}
    texts = [params["text"] for method, params in input_check.STEPS_EN if method == "input.text"]
    assert texts == ["你好", "здравствуйте"]
    assert all(method == "input.key" for method, _ in input_check.STEPS_RU[1:])


def test_the_layouts_come_from_the_device_catalogue():
    french = input_layouts.document("fr-FR")
    assert french["typing"]["keys"]["KeyQ"] == {"vk": 65, "types": ["a", "A"]}
    assert input_layouts.document("de-AT")["id"] == "windows/de-DE"


def ime_log(events: list) -> list[dict]:
    keys = ("type", "key", "code", "keyCode", "composing")
    return [{**dict(zip(keys if len(e) == 5 else ("type", "data"), e)), "trusted": True} for e in events]


def test_a_repeated_composition_counts_once():
    log = ime_log(input_methods.EVENTS)
    end = next(i for i, e in enumerate(log) if e["type"] == "compositionend")
    log.insert(end, {"type": "compositionupdate", "data": "木", "trusted": True})
    assert input_methods.checks({"log": log}) == {"keys of an input method": True}
    log[0]["keyCode"] = 75
    assert input_methods.checks({"log": log}) == {"keys of an input method": False}


def test_input_verdict_needs_every_kind_of_event():
    clicks = [{"type": t, "trusted": True, "target": "d", "detail": d, "button": b}
              for t, d, b in [("click", 1, 0), ("dblclick", 2, 0), ("contextmenu", 1, 2), ("mousedown", 1, 1)]]
    keys = [*input_check.CAPITAL, ["keypress", "!", "Digit1", True]]
    by_value = [{"type": t, "trusted": True, "key": k, "code": c, "shift": s} for t, k, c, s in keys]
    by_value += [{"type": "mousemove", "trusted": True, "x": 450, "y": 300},
                 {"type": "click", "trusted": True, "detail": 1, "ctrl": True}]
    french = [{"type": t, "trusted": True, "key": k, "code": c, "keyCode": n, "ctrl": held, "altGraph": alt_graph}
              for t, k, c, n, held, alt_graph in input_layouts.EVENTS_FR]
    runs = {"en-US": {"log": clicks, "value": input_check.EXPECTED["en-US"], "scrollTop": 200, "windows_on_screen": []},
            "ru-RU": {"log": [], "value": input_check.EXPECTED["ru-RU"], "scrollTop": 0, "windows_on_screen": []},
            "fr-FR": {"log": french, "value": input_check.EXPECTED["fr-FR"], "scrollTop": 0, "windows_on_screen": []},
            "ja-JP": {"log": ime_log(input_methods.EVENTS), "value": input_methods.TYPED, "windows_on_screen": []},
            "values": {"log": by_value, "value": input_check.EXPECTED["values"], "selected": [0, 4], "scrollTop": 0,
                       "cursors": ["text", "pointer"],
                       "windows_on_screen": []}}
    assert all(input_check.verdict(runs).values())
    runs["en-US"]["log"] = clicks[:2]
    assert not input_check.verdict(runs)["right button"]
    runs["fr-FR"]["log"] = french[:-1]
    assert not input_check.verdict(runs)["keys of a French keyboard"]
    runs["values"]["log"] = by_value[1:]
    assert not input_check.verdict(runs)["a capital is typed with the Shift key"]


@pytest.mark.skipif(sys.platform != "win32", reason="windows of a process are a Windows check")
def test_a_session_lists_the_windows_of_its_processes():
    import engine_session

    # A console child has no top-level window; this process's own console window may exist but is not the child's.
    child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(5)"],
                             creationflags=subprocess.CREATE_NO_WINDOW)
    try:
        windows = engine_session.top_level_windows({child.pid})
        assert all(w.pid == child.pid for w in windows)
        assert not any(w.on_screen for w in windows)
    finally:
        child.kill()


def test_the_http3_page_reads_the_protocol_of_every_fetch():
    import http3_check

    page = http3_check.PAGE.decode()
    assert "nextHopProtocol" in page and "URLS" not in page and "ROUNDS" not in page
    assert all(url in page for url in http3_check.URLS)
