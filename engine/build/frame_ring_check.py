"""Frames of an offscreen page through a frame ring (spike A-02), the service's way: a context on a gateway route opens
the page, `frames.open` over `lbc/1` captures it into a ring, and the service's reader (`lb-frames` example
`ring_probe`) reads it while the page animates and again after it stops, reporting frame rate, delivery latency and
the last picture. The model's screen refreshes at `--refresh-rate`.

With --textures the engine also exports the ring's GPU textures (lfr 1.1) and the reader is a texture consumer
(`lb-encoder` example `texture_probe`): frames then carry no pixels, and latency is measured to the frame's fence.

Usage: python engine/build/frame_ring_check.py --out <folder> [--exe <chrome.exe>] [--fps 60] [--refresh-rate 60]
                                               [--textures]
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import common
from engine_session import Pages
from lbc_host import Host, Route

REPO = common.ENGINE.parent
MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROFILE = "00000000-0000-4000-8000-00000000a020"
# A box moves every animation frame for ANIMATE_MS, then the page stands still.
ANIMATE_MS = 7000
PAGE = ("""<!doctype html><meta charset="utf-8"><title>frames</title>
<style>body{margin:0;background:#202830;font:24px Arial;color:#fff}#b{position:absolute;top:120px;width:80px;
height:80px;background:#e85}</style><p>Luzarix frame ring</p><div id="b"></div><script>
const box = document.getElementById("b"), start = performance.now();
const tick = (now) => { box.style.left = (40 + (now - start) / 4 % 900) + "px";
  if (now - start < ANIMATE_MS) requestAnimationFrame(tick);
  else fetch("/report", {method: "POST", body: JSON.stringify({still: true})}); };
requestAnimationFrame(tick);
</script>""").replace("ANIMATE_MS", str(ANIMATE_MS)).encode()


PROBES = {False: ("lb-frames", "ring_probe"), True: ("lb-encoder", "texture_probe")}


def probe(ring: str, seconds: int, picture: Path | None, textures: bool) -> dict:
    crate, example = PROBES[textures]
    command = ["cargo", "run", "-q", "-p", crate, "--example", example, "--", ring, str(seconds)]
    if picture:
        command.append(str(picture))
    out = subprocess.run(command, cwd=REPO / "service", capture_output=True, text=True).stdout.strip()
    return json.loads(out.splitlines()[-1]) if out else {"error": "no output"}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--fps", type=int, default=60)
    parser.add_argument("--refresh-rate", type=int, default=60)
    parser.add_argument("--textures", action="store_true")
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    # Build the reader first, so its compile time does not eat the measured window.
    crate, example = PROBES[args.textures]
    subprocess.run(["cargo", "build", "-q", "-p", crate, "--example", example], cwd=REPO / "service", check=True)
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    model["device"]["screens"][0]["refresh_hz"] = args.refresh_rate
    pages = Pages({"/": PAGE})
    route = Route()
    host = Host(args.exe, Path(tempfile.mkdtemp(prefix="lb-frames-")), route=route)
    try:
        host.start()
        started = time.monotonic()
        host.open(PROFILE, model, host.host_dir.parent / "user-data", [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        time.sleep(1)
        handle = host.call("frames.open", {"profile": PROFILE, "page": page, "max_fps": args.fps,
                                           "kind": "texture" if args.textures else "ring"})
        moving = probe(handle["name"], 4, args.out / "moving.bmp", args.textures)
        # The page reports when its animation ends; the last frames settle within a second.
        if not pages.wait(1, ANIMATE_MS / 1000 + 30):
            raise SystemExit("the page did not finish its animation")
        time.sleep(1)
        still = probe(handle["name"], 3, args.out / "still.bmp", args.textures)
        host.call("frames.close", {"profile": PROFILE, "frames": handle["frames"]})
    finally:
        host.stop()
        pages.close()
        route.close()
    result = {"handle": handle, "textures": args.textures, "fps_limit": args.fps, "refresh_rate": args.refresh_rate,
              "animating": moving, "still": still}
    (args.out / "frames.json").write_text(json.dumps(result, indent=1), encoding="utf-8")
    print(json.dumps(result, indent=1))
    return 0 if moving.get("frames") and still.get("frames", 1) <= 2 else 1


if __name__ == "__main__":
    sys.exit(main())
