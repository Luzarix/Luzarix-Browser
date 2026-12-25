"""A site one is signed in to: a lasting and a session cookie, and client hints it asked to be told from then on."""

from __future__ import annotations

import json
import secrets
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HINTS = ("sec-ch-ua-platform-version", "sec-ch-ua-full-version-list", "sec-ch-device-memory")
WORKER = b"""addEventListener('install', () => skipWaiting());
addEventListener('activate', (event) => event.waitUntil(clients.claim()));"""


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def reply(self, body: bytes, kind: str = "text/html; charset=utf-8", status: int = 200, headers=()) -> None:
        self.send_response(status)
        for name, value in (("Content-Type", kind), ("Content-Length", str(len(body))), *headers):
            self.send_header(name, value)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self) -> None:  # noqa: N802
        given: dict[str, str] = self.server.given
        if self.path == "/worker.js":
            self.reply(WORKER, "text/javascript")
        elif self.path == "/sign-in":
            ages = {"lasting": "Max-Age=86400; ", "session": ""}
            cookies = [("Set-Cookie", f"{name}={given[name]}; Path=/; {age}HttpOnly; SameSite=Lax")
                       for name, age in ages.items()]
            self.reply(b"<!doctype html><title>signed in</title>", headers=(*cookies, ("Accept-CH", ", ".join(HINTS))))
        elif self.path == "/account":
            brought = {part.strip() for part in self.headers.get("Cookie", "").split(";")}
            seen = {**{name: f"{name}={value}" in brought for name, value in given.items()},
                    "hints": [name for name in HINTS if self.headers.get(name)]}
            self.reply(f"<!doctype html><title>account</title><pre>{json.dumps(seen)}</pre>".encode())
        else:
            self.reply(b"", status=404)

    def log_message(self, *_: object) -> None:
        pass


class SignIn:
    """`with SignIn() as site: site.url("/sign-in")`; `/account` tells what the browser still brings."""

    def __enter__(self) -> "SignIn":
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        self.server.daemon_threads = True
        self.server.given = {name: secrets.token_hex(16) for name in ("lasting", "session")}
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return self

    def url(self, path: str) -> str:
        return f"http://127.0.0.1:{self.server.server_port}{path}"

    def __exit__(self, *_: object) -> None:
        self.server.shutdown()
