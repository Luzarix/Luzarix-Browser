"""The bench's own site on loopback: the same pages every time, whatever the internet does."""

from __future__ import annotations

import threading
import zlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

BLANK = "about:blank"
STYLE = """body{font:16px/1.5 Arial,sans-serif;margin:0}main{max-width:1100px;margin:auto;display:grid;gap:16px;
grid-template-columns:repeat(4,1fr)}nav a{margin:8px}article{border:1px solid #ddd;border-radius:8px;padding:12px}
img{width:100%;height:140px;object-fit:cover}"""
SCRIPT = """const items = [];
document.querySelectorAll('article').forEach((card, index) => {
  items.push({index, text: card.textContent, tags: Array.from({length: 200}, (_, n) => 'tag ' + index + ' ' + n)});
  card.querySelector('button').onclick = () => card.classList.toggle('chosen');
});
setInterval(() => { document.querySelector('#clock').textContent = new Date().toLocaleTimeString(); }, 1000);"""
# Tells of each key when the page got it, on the clock both processes share.
KEYS = """<!doctype html><title>keys</title><input id="field" autofocus><script>
const seen = [];
addEventListener('keydown', (event) => seen.push(performance.timeOrigin + event.timeStamp));
</script>"""
MOTION = """<!doctype html><title>motion</title><style>div{width:200px;height:200px;background:#36c}</style><div></div>
<script>const box = document.querySelector('div');
const move = (at) => { box.style.transform = `translateX(${at / 5 % 800}px)`; requestAnimationFrame(move); };
requestAnimationFrame(move);</script>"""


def picture(seed: int, width: int = 640, height: int = 360) -> bytes:
    """A PNG of slanted bands: a real picture's work for the decoder and the memory."""
    def chunk(kind: bytes, body: bytes) -> bytes:
        return len(body).to_bytes(4, "big") + kind + body + zlib.crc32(kind + body).to_bytes(4, "big")

    band = bytes(((x * seed) ^ (x >> 3)) & 255 for x in range(width) for _ in range(3))
    rows = b"".join(b"\0" + band[y * 3:] + band[:y * 3] for y in range(height))
    header = width.to_bytes(4, "big") + height.to_bytes(4, "big") + bytes((8, 2, 0, 0, 0))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", header) + chunk(b"IDAT", zlib.compress(rows, 1)) + chunk(b"IEND", b"")


def catalogue(number: int, cards: int = 60) -> str:
    """A page of a shop: cards with pictures, links, buttons, a form and a script that keeps running."""
    links = "".join(f'<a href="/shop/{n}">Section {n}</a>' for n in range(1, 9))
    body = "".join(
        f'<article><img src="/picture/{(number * 7 + card) % 24}.png" alt=""><h3>Item {number}-{card}</h3>'
        f'<p>{"A line about the item. " * 6}</p><a href="/shop/{card % 8 + 1}">More</a> <button>Choose</button></article>'
        for card in range(cards))
    return (f'<!doctype html><html lang="en"><meta charset="utf-8"><title>Section {number}</title><style>{STYLE}</style>'
            f'<nav>{links}</nav><p id="clock"></p><form><input name="q" placeholder="Search"><select><option>New'
            f'<option>Old</select></form><main>{body}</main><script>{SCRIPT}</script></html>')


def answer(path: str) -> tuple[str, bytes] | None:
    path = path.split("?")[0]
    if path.startswith("/shop/") and path[6:].isdigit():
        return "text/html; charset=utf-8", catalogue(int(path[6:])).encode()
    if path.startswith("/picture/") and path[9:-4].isdigit():
        return "image/png", picture(int(path[9:-4]) + 1)
    page = {"/keys": KEYS, "/motion": MOTION}.get(path)
    return ("text/html; charset=utf-8", page.encode()) if page else None


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    made: dict[str, tuple[str, bytes] | None] = {}

    def do_GET(self) -> None:  # noqa: N802
        self.server.clients.append(self.client_address[1])
        if self.path not in self.made:
            self.made[self.path] = answer(self.path)
        kind, body = self.made[self.path] or ("text/plain", b"")
        self.send_response(200 if body else 404)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_: object) -> None:
        pass


class PageServer(ThreadingHTTPServer):
    """Room for every connection a browser opens at one moment: Python's own queue holds five and refuses the next."""

    request_queue_size = 128


class Site:
    """`with Site() as site: site.url("/shop/1")`. `port`: that of an earlier site, whose storage the profiles have."""

    def __init__(self, port: int = 0):
        self.port = port

    def __enter__(self) -> "Site":
        self.server = PageServer(("127.0.0.1", self.port), Handler)
        self.port = self.server.server_port
        self.server.daemon_threads = True
        self.server.clients = []
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return self

    @property
    def clients(self) -> list[int]:
        """The port each request came from."""
        return self.server.clients

    def url(self, path: str, host: str = "127.0.0.1") -> str:
        return f"http://{host}:{self.server.server_port}{path}"

    def __exit__(self, *_: object) -> None:
        self.server.shutdown()
