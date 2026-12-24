"""Start a profile, open a page and save a few of its frames as PNG files, read from shared memory (Windows).

Run with the service installed (`lbd` on the PATH) or `LB_LBD` naming it: python examples/save_frames.py [folder]"""

import struct
import sys
import zlib
from pathlib import Path

from luzarix_browser import Client, Frame, FrameRing, NotFound


def png(frame: Frame) -> bytes:
    """The frame as an RGB PNG; numpy is not needed."""
    rows = bytearray()
    for y in range(frame.height):
        row = frame.pixels[y * frame.stride:y * frame.stride + frame.width * 4]
        rgb = bytearray(frame.width * 3)
        rgb[0::3], rgb[1::3], rgb[2::3] = row[2::4], row[1::4], row[0::4]
        rows += b"\0" + rgb

    def chunk(kind: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))

    header = struct.pack(">IIBBBBB", frame.width, frame.height, 8, 2, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(bytes(rows))) \
        + chunk(b"IEND", b"")


def main(folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    with Client.connect(events=["profile.*", "page.*"]) as browser:
        try:
            browser.profiles.delete(profile="Frames example")
        except NotFound:
            pass
        browser.profiles.create(meta={"name": "Frames example"}, device={"generate": {"os": "windows"}})
        browser.profiles.start(profile="Frames example")
        browser.wait_event("profile.state", lambda p: p.get("status") == "running", timeout=120)
        browser.pages.open(profile="Frames example", url="https://example.com/")
        delivery = browser.frames.open(profile="Frames example", kind="ring", max_fps=10)
        with FrameRing(delivery["name"]) as ring:
            for index in range(3):
                # A still page draws nothing new: stop at the first quiet two seconds.
                frame = ring.read(timeout=2)
                if frame is None:
                    break
                path = folder / f"frame-{index}.png"
                path.write_bytes(png(frame))
                print(path, f"{frame.width}x{frame.height}", "changed:", frame.damage or "all")
        browser.frames.close(profile="Frames example", frames=delivery["frames"])
        browser.profiles.stop(profile="Frames example")
        browser.profiles.delete(profile="Frames example")


if __name__ == "__main__":
    main(Path(sys.argv[1] if len(sys.argv) > 1 else "frames"))
