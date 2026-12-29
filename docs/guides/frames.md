# Frames

A program gets a page's pictures from the engine's compositor, with no window on the screen. Reference:
[`frames.md`](../reference/frames.md) (memory layout, stream format).

<!-- example: examples/frames.py -->
```python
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
```

## Which delivery

| Delivery | Call | For |
|---|---|---|
| Shared memory | `frames.open`, `kind: "ring"` | Any language on the same computer; pixels are B, G, R, X |
| GPU textures | `frames.open`, `kind: "texture"` | Drawing without a copy through memory (D3D11) |
| Video | `stream.start` | A web page (WebCodecs) through a loopback WebSocket, or an `.h264` file |

## What to know

- `max_fps` and `max_size` limit a delivery. Each client opens its own; it ends with `frames.close` or with the
  connection that opened it.
- A picture is produced only when the page changes, so a read that times out is normal.
- A ring is closed and followed by another of the same name when the page's size changes.
- **Readers**: `FrameRing` in the Python and Go libraries, `frames::FrameReader` in Rust; textures are read by the
  Rust library ([embedding in Rust](embedding-rust.md)). A viewer page for the video stream is in
  [`clients/typescript/examples`](../../clients/typescript/examples/viewer.html).
- **Cursor.** It is not part of the picture. Listen to `page.cursor` and show the cursor it names.
- **What lies over the page** is in the picture too: its popups (a `<select>` list, a date or colour picker) and the
  browser's own windows (context menu, suggestions, an extension's popup). Input at a point of them reaches them.
  `pages.screenshot` shows the page alone.

## Limits

- Shared memory and textures: the same computer and the same user. Rings are read on Windows.
- The video is H.264 only, made by the computer's encoder (hardware when there is one).
- Python and Go do not read texture frames.
