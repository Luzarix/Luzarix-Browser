# luzarix-browser — Python client of Luzarix Browser

Talks to the per-user service `lbd` over the local API `lba/1` ([`docs/reference/api.md`](../../docs/reference/api.md)).
No dependencies; Python 3.10 or newer; Windows (named pipe) and macOS (Unix socket).

```
pip install "git+https://github.com/Luzarix/Luzarix-Browser#subdirectory=clients/python"
```

```python
from luzarix_browser import Client

with Client.connect(events=["profile.*", "page.*"]) as browser:
    browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows", "country": "DE"}})
    browser.profiles.start(profile="Shop")
    browser.wait_event("profile.state", lambda p: p.get("status") == "running")
    browser.pages.open(profile="Shop", url="https://example.com/")
    print(browser.tracer.snapshot(profile="Shop", format="text")["text"])
    browser.profiles.stop(profile="Shop")
```

- **Groups are attributes.** `browser.profiles.start(profile="Shop")` calls `profiles.start`; the keyword arguments are
  the params of the method. Only methods of the API exist (`_methods.py` is generated from
  `docs/reference/api.schema.json`: `python tools/generate_methods.py`). `browser.call("some.method", {...})` reaches a
  method a newer service has.
- **Typed params and results**: `luzarix_browser.types` holds a `TypedDict` for every params, result and event payload
  (`from luzarix_browser.types import ProfileInfo`), and both clients declare their groups with them, so an editor or a
  type checker knows each method's keyword arguments and what it returns. They describe the plain dictionaries the
  client works with: nothing is converted at run time, and `typing_extensions` is only read by type checkers.
- **Errors are typed by kind**: `except NotFound`, `except Conflict`, … (`luzarix_browser.errors`); `error.kind`,
  `error.retryable` and `error.detail` carry the rest. A broken connection raises `ConnectionClosed`.
- **Events**: list the ones you want in `connect(events=[...])` (exact names or groups such as `page.*`), then
  `next_event(timeout)` or `wait_event(name, where, timeout)`.
- **`AsyncClient`** is the same for asyncio programs (`await AsyncClient.connect(...)`, `await client.profiles.list()`).
- **The service starts on demand**: with no `lbd` listening, `connect()` starts it (found by `LB_LBD`, on the PATH or
  as the installed program) and waits up to 10 s. `connect(start_service=False)` raises `ServiceUnavailable` instead.
- `LB_API_ENDPOINT` names another endpoint (a second service for development); `connect(endpoint=...)` too. `LB_LBD` with
  the `lbd` of a [portable copy](../../docs/guides/portable.md) means the service of that copy.

- **Frames** of a page, straight from shared memory (Windows): `FrameRing(name).read(timeout)` gives the newest picture
  as bytes (B, G, R, X) with the rectangles that changed, or as a numpy array when numpy is there. The reader takes a
  consumer entry of the ring and sleeps until the writer signals a new picture
  ([`docs/reference/frames.md`](../../docs/reference/frames.md)); `examples/save_frames.py` saves a few as PNG files.
  Texture frames (`kind="texture"`, D3D11 shared textures) are not read by this library.

```python
delivery = browser.frames.open(profile="Shop", kind="ring", max_fps=30)
with FrameRing(delivery["name"]) as ring:
    while frame := ring.read(timeout=5):
        show(frame.pixels, frame.width, frame.height, frame.stride)   # B, G, R, X
```

## Tests

```
cargo build --workspace            # in service/: lbd and the fake engine
python -m pytest clients/python    # a real lbd on its own data folder and endpoint, the fake engine as the engine
```

Tests that need `lbd` skip when it is not built.
