"""Frames: read a page's pictures from shared memory, then record them as an H.264 video (Windows)."""

import tempfile
import time
from pathlib import Path

from luzarix_browser import Client, FrameRing

with Client.connect(client="guide/1.0", events=["profile.state", "page.cursor"]) as browser:
    browser.profiles.create(meta={"name": "Viewed"})
    browser.profiles.start(profile="Viewed")
    browser.wait_event("profile.state", lambda p: p["status"] == "running", timeout=120)
    browser.pages.open(profile="Viewed", url="https://example.com/")

    delivery = browser.frames.open(profile="Viewed", kind="ring", max_fps=30,
                                   max_size={"width": 1280, "height": 720})
    with FrameRing(delivery["name"]) as ring:
        for _ in range(3):
            frame = ring.read(timeout=5)  # None when nothing new came: the picture did not change
            if frame is not None:
                print("frame", frame.number, f"{frame.width}x{frame.height}", "bytes:", len(frame.pixels))
    browser.frames.close(profile="Viewed", frames=delivery["frames"])

    with tempfile.TemporaryDirectory() as folder:
        video = Path(folder) / "page.h264"
        stream = browser.stream.start(profile="Viewed", fps=30, to={"file": str(video)})
        time.sleep(1.5)
        totals = browser.stream.stop(profile="Viewed", stream=stream["stream"])
        print("video:", totals["frames"], "frames,", totals["bytes"], "bytes")

    browser.profiles.stop(profile="Viewed")
    browser.profiles.delete(profile="Viewed")
