"""Frames of a page read from the ring of a real service (the fake engine draws a bar moving over a grey page)."""

from __future__ import annotations

import sys
import time

import pytest

from luzarix_browser import FrameRing

pytestmark = pytest.mark.skipif(sys.platform != "win32", reason="rings are read on Windows only")


@pytest.fixture
def page(client):
    client.profiles.create(meta={"name": "Frames"})
    client.profiles.start(profile="Frames")
    client.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=60)
    client.pages.open(profile="Frames", url="https://example.com/")
    yield client
    client.profiles.stop(profile="Frames", force=True)


def test_a_reader_gets_each_newest_frame_once(page):
    delivery = page.frames.open(profile="Frames", kind="ring", max_fps=30)
    with FrameRing(delivery["name"]) as ring:
        frames = [ring.read(timeout=5) for _ in range(5)]
        numbers = [frame.number for frame in frames]
        assert numbers == sorted(set(numbers))
        last = frames[-1]
        assert (last.width, last.height) == (delivery["width"], delivery["height"])
        assert len(last.pixels) == last.stride * last.height
        assert {last.pixels[0], last.pixels[-4]} <= {0x80, 0xE0}
        assert 0 <= time.perf_counter_ns() // 1000 - last.time_us < 2_000_000
        page.frames.close(profile="Frames", frames=delivery["frames"])
        begun = time.monotonic()
        while ring.read(timeout=5):
            pass
        assert time.monotonic() - begun < 4


def test_memory_that_is_no_ring_is_refused():
    with pytest.raises(OSError):
        FrameRing(r"Local\luzarix-browser-frames-nobody")
