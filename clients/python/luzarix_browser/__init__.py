"""Client library of Luzarix Browser: talks to the per-user service `lbd` over the local API `lba/1`.

    from luzarix_browser import Client

    with Client.connect(events=["profile.*", "page.*"]) as browser:
        profile = browser.profiles.create(meta={"name": "Shop"}, device={"generate": {"os": "windows"}})
        browser.profiles.start(profile="Shop")
        page = browser.pages.open(profile="Shop", url="https://example.com/")
        print(browser.tracer.snapshot(profile="Shop", format="text")["text"])
        browser.profiles.stop(profile="Shop")

`AsyncClient` is the same for asyncio programs. The service is started when none runs.
"""

__version__ = "0.1.0"

from . import errors  # noqa: E402
from .aio import AsyncClient  # noqa: E402
from .connection import Event  # noqa: E402
from .errors import *  # noqa: E402,F401,F403
from .frames import Frame, FrameRing  # noqa: E402
from .sync import Client  # noqa: E402

__all__ = ["AsyncClient", "Client", "Event", "Frame", "FrameRing", "errors", "__version__", *errors.__all__]
