"""Pure parts of the window checks (spike A-01): signal flattening, the screen spec of a run, the driver's steps,
and the windows found by a session."""

from __future__ import annotations

import subprocess
import sys

import pytest

import input_check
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


def test_every_scenario_settles_acts_and_pictures():
    for name, steps in offscreen_popups.SCENARIOS.items():
        planned = offscreen_popups.actions(steps)
        assert planned[0] == {"wait_ms": offscreen_popups.SETTLE_MS}, name
        assert planned[-1] == {"snapshot": "shot"}, name
        assert planned[1:-2] == steps, name


def test_input_latency_takes_the_first_handler_after_each_step():
    marks = [{"step": 1, "ms": 100.0}, {"step": 2, "ms": 200.0}, {"step": 3, "ms": 300.0}]
    events = [{"t": 100.4}, {"t": 101.0}, {"t": 250.0}, {"t": 99.0}]
    # Step 3 has no event before the end: no sample.
    assert input_check.latencies(marks, events) == pytest.approx([0.4, 50.0])


def test_input_steps_cover_both_layouts_and_both_ime_languages():
    layouts = {step.get("layout") for step in input_check.STEPS if "key" in step}
    commits = [step["commit"] for step in input_check.STEPS if "commit" in step]
    assert {"en-US", "ru-RU"} <= layouts
    assert commits == ["你好", "здравствуйте"]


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
