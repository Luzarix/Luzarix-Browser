"""Checks that a built engine starts and renders: runs it headless on a page served from memory, which reports back
the browser's full version, the size of what it drew, the WebGL renderer and `navigator.webdriver`.

Usage: python engine/build/probe.py [<chrome.exe>] [--no-sandbox]   (default: out/dev of the pinned version)

chrome.exe may hand over to a browser process it starts itself and exit at once, so the probe waits for the page's
report, not for the process; afterwards it ends every process that carries its profile folder.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

import common

PAGE = b"""<!doctype html><meta charset="utf-8"><title>probe</title><h1 id="h">Luzarix probe</h1><script>
(async () => {
  const hints = await navigator.userAgentData.getHighEntropyValues(["fullVersionList"]);
  const gl = document.createElement("canvas").getContext("webgl");
  const debug = gl && gl.getExtension("WEBGL_debug_renderer_info");
  await fetch("/report", {method: "POST", body: JSON.stringify({
    fullVersionList: hints.fullVersionList,
    headingWidth: document.getElementById("h").getBoundingClientRect().width,
    webgl: debug ? gl.getParameter(debug.UNMASKED_RENDERER_WEBGL) : null,
    webdriver: navigator.webdriver,
  })});
})();
</script>"""
WAIT_SECONDS = 60


def serve(reports: list) -> HTTPServer:
    """A loopback server: the page for GET, the report for POST."""

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.end_headers()
            self.wfile.write(PAGE)

        def do_POST(self):
            reports.append(json.loads(self.rfile.read(int(self.headers.get("Content-Length", 0)))))
            self.send_response(204)
            self.end_headers()

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server


def end_processes(marker: str) -> None:
    """Ends every chrome.exe whose command line carries `marker` (the probe's profile folder)."""
    script = ("Get-CimInstance Win32_Process -Filter \"Name='chrome.exe'\" | Where-Object { $_.CommandLine -like '*"
              + marker + "*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }")
    subprocess.run(["powershell", "-NoProfile", "-Command", script], check=False)


def probe(exe: Path, extra: list[str]) -> dict:
    """Starts `exe` on the probe page; returns the page's report (`None` after a minute without one)."""
    reports: list = []
    server = serve(reports)
    profile = Path(tempfile.mkdtemp(prefix="lb-probe-"))
    args = [str(exe), "--headless=new", "--no-first-run", f"--user-data-dir={profile}",
            f"http://127.0.0.1:{server.server_port}/", *extra]
    start = time.monotonic()
    subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    while not reports and time.monotonic() - start < WAIT_SECONDS:
        time.sleep(0.1)
    seconds = round(time.monotonic() - start, 1)
    end_processes(profile.name)
    server.shutdown()
    return {"seconds": seconds, "report": reports[0] if reports else None}


def main() -> int:
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    extra = [a for a in sys.argv[1:] if a.startswith("--")]
    default = common.work_root(None) / common.Pins.read().chromium / "src/out/dev/chrome.exe"
    exe = Path(args[0]) if args else default
    outcome = probe(exe, extra)
    print(json.dumps(outcome, indent=1))
    return 0 if outcome["report"] else 1


if __name__ == "__main__":
    sys.exit(main())
