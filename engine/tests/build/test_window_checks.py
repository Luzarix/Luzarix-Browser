"""Pure parts of the window checks (spike A-01): signal flattening, the screen spec of a run, the driver's steps,
and the windows found by a session."""

from __future__ import annotations

import subprocess
import sys

import pytest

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
