"""The web server of the checks' pages."""

from __future__ import annotations

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class PageServer(ThreadingHTTPServer):
    """A server on a free port of 127.0.0.1 with room for every connection a browser opens at one moment. Python's own
    queue holds five; the next one is refused, and with it a frame, a worker or a request of the page under test."""

    request_queue_size = 128

    def __init__(self, handler: type[BaseHTTPRequestHandler]):
        super().__init__(("127.0.0.1", 0), handler)
