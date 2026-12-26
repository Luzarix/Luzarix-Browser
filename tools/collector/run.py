"""Runs the collector page in a local Chrome without a window and saves what it collected.

The page is served on 127.0.0.1 only and posts its result back to the same local server; nothing leaves the
computer. The browser gets a fresh temporary profile and the real GPU (ANGLE on D3D11). Window and screen values of
a windowless browser are not the device's: the device model takes those from the OS (like-host).

The page cannot read the GPU's dedicated video memory; the runner adds it to the result as `vram_mb` (MiB, as DXGI
reports it on Windows) from the OS.

Usage: python tools/collector/run.py --chrome <chrome.exe> --out <result.json> [--timeout 60]
"""

from __future__ import annotations

import argparse
import http.server
import json
import shutil
import subprocess
import tempfile
import threading
from pathlib import Path

from video_memory import dedicated_video_memory_mb

HERE = Path(__file__).resolve().parent


class Handler(http.server.BaseHTTPRequestHandler):
    """Serves the collector's files (read into memory: no file handles on the sources' drive) and accepts one
    POST /result."""

    result: bytes | None = None
    received = threading.Event()
    files = {"/index.html": ("text/html; charset=utf-8", "index.html"),
             "/gpu.js": ("text/javascript; charset=utf-8", "gpu.js"),
             "/collector.js": ("text/javascript; charset=utf-8", "collector.js")}

    def do_GET(self):  # noqa: N802 (http.server naming)
        path = self.path.split("?", 1)[0]
        if path not in self.files:
            self.send_error(404)
            return
        kind, name = self.files[path]
        body = (HERE / name).read_bytes()
        self.send_response(200)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_POST(self):  # noqa: N802 (http.server naming)
        if self.path != "/result":
            self.send_error(404)
            return
        length = int(self.headers.get("content-length", "0"))
        Handler.result = self.rfile.read(min(length, 16 << 20))
        self.send_response(204)
        self.end_headers()
        Handler.received.set()

    def log_message(self, *args):  # quiet
        pass


def chrome_command(chrome: Path, url: str, profile: Path) -> list[str]:
    # No sandbox: the browser opens only this local page, and the sandbox cannot read an executable on a drive
    # whose folders do not grant the AppContainer SIDs read access (Chromium's "Sandbox cannot access executable").
    return [str(chrome), "--headless=new", "--no-sandbox", "--use-angle=d3d11", "--enable-gpu",
            "--ignore-gpu-blocklist", "--no-first-run", "--no-default-browser-check", "--disable-extensions",
            f"--user-data-dir={profile}", "--window-size=1920,1080", url]


def with_video_memory(result: dict) -> dict:
    """The result with `vram_mb` (dedicated video memory of the GPU the page saw, MiB) after `hardware`; the page
    cannot read it, the OS tells (`video_memory.py`). Left out when it cannot be told."""
    renderer = result.get("webgl", {}).get("unmasked_renderer", "")
    vram = dedicated_video_memory_mb(renderer) if renderer else None
    if vram is None:
        return result
    ordered: dict = {}
    for key, value in result.items():
        if key != "vram_mb":
            ordered[key] = value
        if key == "hardware":
            ordered["vram_mb"] = vram
    ordered.setdefault("vram_mb", vram)
    return ordered


def run(chrome: Path, out: Path, timeout: float) -> int:
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    url = f"http://127.0.0.1:{server.server_address[1]}/index.html?post=/result"
    profile = Path(tempfile.mkdtemp(prefix="lb-collector-"))
    browser = subprocess.Popen(chrome_command(chrome, url, profile), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        if not Handler.received.wait(timeout):
            print("the page did not report within the timeout")
            return 1
        result = with_video_memory(json.loads(Handler.result or b"{}"))
        out.parent.mkdir(parents=True, exist_ok=True)
        data = (json.dumps(result, indent=1, ensure_ascii=False) + "\n").encode("utf-8")
        out.write_bytes(data)
        print(f"saved {out} ({len(data)} bytes), video memory {result.get('vram_mb', 'unknown')} MiB")
        return 0
    finally:
        browser.kill()
        browser.wait(timeout=30)
        server.shutdown()
        shutil.rmtree(profile, ignore_errors=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--chrome", required=True, type=Path)
    parser.add_argument("--out", required=True, type=Path)
    parser.add_argument("--timeout", type=float, default=60)
    args = parser.parse_args()
    return run(args.chrome, args.out, args.timeout)


if __name__ == "__main__":
    raise SystemExit(main())
