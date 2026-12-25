"""The cases of `failures.py`: what each breaks under a profile, and what must be seen after it."""

from __future__ import annotations

import time
from contextlib import suppress

import processes
from browser import Browser
from pages import Site
from proxy import FAR, Proxy
from roles import end
from session_end import end_session

from luzarix_browser.errors import LuzarixError

KEEP = "localStorage.kept = 'yes'; document.cookie = 'kept=yes; max-age=86400'"
KEPT = "[localStorage.kept, document.cookie]"
DATA = ["yes", "kept=yes"]
RECOVERY = 60


class Case:
    """One running service with a site; `browser` changes when the service is started again."""

    def __init__(self, settings, site: Site):
        self.settings, self.site = settings, site
        self.browser = Browser(settings).__enter__()
        self.engines: set[int] = set()
        self.recovery = 0.0   # the longest time until something worked again
        self.host = "127.0.0.1"   # the site's address for the profile

    def close(self) -> None:
        self.browser.__exit__()

    def new_profile(self, **params) -> str:
        """A running profile that has stored data and read it back after a clean stop."""
        profile = self.browser.create(f"failure-{time.time_ns()}", **params)
        self.browser.start(profile)
        self.go(profile)
        self.browser.evaluate(profile, KEEP)
        self.browser.stop(profile)
        self.browser.start(profile)
        self.engines = set(self.browser.engine_processes())
        return profile

    def go(self, profile: str, path: str = "/shop/1") -> None:
        self.browser.call("pages.navigate", profile=profile, url=self.site.url(path, self.host), timeout_ms=20_000)

    def data(self, profile: str) -> list:
        self.go(profile)
        return self.browser.evaluate(profile, KEPT)

    def end(self, role: str) -> None:
        found = [process for process, kind in self.browser.engine_processes().items() if kind == role]
        if not found:
            raise RuntimeError(f"no {role} process: {sorted(self.browser.engine_processes().values())}")
        for process in found:
            with suppress(OSError):   # gone together with the one before it
                end(process)

    def running(self, name: str) -> list[int]:
        """The engine processes seen last that still run."""
        return [p.id for p in processes.snapshot() if p.id in self.engines and p.name == name]

    def left(self, seconds: float) -> int:
        """How many engine processes are still there after `seconds`: Windows ends them a moment after the service."""
        until = time.monotonic() + seconds
        while (left := len(self.running(self.settings.exe.name))) and time.monotonic() < until:
            time.sleep(0.2)
        return left

    def status(self, profile: str) -> str:
        return self.browser.call("profiles.get", profile=profile)["status"]

    def again(self, action):
        """What `action` answers once it works again."""
        begun = time.monotonic()
        while True:
            try:
                return action()
            except (LuzarixError, TimeoutError) as error:
                if time.monotonic() > begun + RECOVERY:
                    return f"{type(error).__name__}: {error}"
                print(f"  not yet: {type(error).__name__}: {error}", flush=True)
                time.sleep(0.5)
            finally:
                self.recovery = max(self.recovery, time.monotonic() - begun)

    def service_again(self, between=lambda: None) -> None:
        """The service ends without warning and starts again."""
        self.browser.service.process.kill()
        self.browser.service.process.wait()
        self.browser.client.close()
        between()
        self.browser = Browser(self.settings, keep=True).__enter__()


def tab(case: Case) -> dict:
    """The page's own process."""
    profile = case.new_profile()
    case.go(profile)
    case.end("renderer")
    time.sleep(1)
    return {"status": case.status(profile), "data": case.again(lambda: case.data(profile))}


def graphics(case: Case) -> dict:
    profile = case.new_profile()
    case.go(profile)
    case.end("gpu-process")
    picture = case.again(lambda: bool(case.browser.call("pages.screenshot", profile=profile)["data"]))
    return {"status": case.status(profile), "picture": picture, "data": case.again(lambda: case.data(profile))}


def network(case: Case) -> dict:
    profile = case.new_profile()
    case.go(profile)
    case.end("network.mojom.NetworkService")
    return {"data": case.again(lambda: case.data(profile)), "status": case.status(profile)}


def engine(case: Case) -> dict:
    """The whole engine of a profile: the service starts it again and the tabs come back."""
    profile = case.new_profile()
    case.go(profile, "/shop/2")
    time.sleep(3)
    before = set(case.browser.engine_processes())
    case.end("browser")
    case.browser.wait_status(profile, "crashed")
    case.browser.wait_status(profile, "running")
    page = case.again(lambda: case.browser.call("pages.list", profile=profile)["pages"][0]["url"])
    return {"page": str(page).removeprefix(case.site.url("")), "data": case.again(lambda: case.data(profile)),
            "left": len(before & set(case.browser.engine_processes()))}


def service(case: Case) -> dict:
    """The service: its engines end with it, and nothing of the profiles is lost."""
    profile = case.new_profile()
    left = []
    case.service_again(lambda: left.append(case.left(20)))
    status = case.status(profile)
    case.browser.start(profile)
    return {"left": left[0], "status": status, "data": case.data(profile)}


def ended_with(case: Case, end_service) -> dict:
    """What a page stored a moment before the service was asked to end is there after its next start."""
    profile = case.new_profile()
    case.go(profile)
    case.browser.evaluate(profile, "document.cookie = 'last=moment; max-age=86400'; localStorage.last = 'moment'")
    end_service()
    case.browser.service.process.wait(60)
    left = case.left(5)
    case.browser = Browser(case.settings, keep=True).__enter__()
    case.browser.start(profile)
    case.go(profile)
    seen = case.browser.evaluate(profile, "[localStorage.last, document.cookie.includes('last=moment')]")
    return {"left": left, "last moment": seen}


def shutdown(case: Case) -> dict:
    """`service.shutdown` with running profiles."""
    return ended_with(case, lambda: case.browser.call("service.shutdown", stop_profiles=True))


def session(case: Case) -> dict:
    """The user signs out or restarts the computer."""
    return ended_with(case, lambda: end_session(case.browser.service.process.pid))


def files(case: Case) -> dict:
    """A power cut can leave a file full of zeros: the version before it takes its place."""
    profile = case.new_profile()
    folder = case.settings.data_dir / "profiles" / profile

    def damage() -> None:
        time.sleep(3)   # the engines end
        for file in (folder / "profile.json", folder / "state.json", case.settings.data_dir / "secrets.bin"):
            file.write_bytes(bytes(file.stat().st_size))

    case.service_again(damage)
    listed = profile in [entry["id"] for entry in case.browser.call("profiles.list")["profiles"]]
    if not listed:
        return {"listed": False}
    case.browser.start(profile)
    return {"listed": True, "data": case.data(profile)}


def proxy(case: Case) -> dict:
    """A proxy that goes away: pages fail, nothing goes around it, and it works again when it is back."""
    way = Proxy()
    case.host = FAR
    profile = case.new_profile(proxy_url=f"socks5://127.0.0.1:{way.port}")
    way.down()
    before = len(case.site.clients)
    failure = None
    try:
        case.go(profile, "/shop/3")
    except LuzarixError as error:
        failure = str(error).split(":")[0]
    served = len(case.site.clients) - before
    ports = len(way.ports)
    way.up()
    data = case.again(lambda: case.data(profile))
    return {"failure": failure, "served without it": served, "data": data, "through it": len(way.ports) > ports,
            "around it": sum(port not in way.ports for port in case.site.clients)}


def cycles(case: Case) -> dict:
    """Starts and stops leave no process behind."""
    profile = case.browser.create("cycles")
    for _ in range(case.settings.cycles):
        case.browser.start(profile)
        case.browser.stop(profile)
    time.sleep(2)
    return {"left": len(case.browser.engine_processes())}


WANTED = {
    tab: {"status": "running", "data": DATA},
    graphics: {"status": "running", "picture": True, "data": DATA},
    network: {"data": DATA, "status": "running"},
    engine: {"page": "/shop/2", "data": DATA, "left": 0},
    service: {"left": 0, "status": "stopped", "data": DATA},
    shutdown: {"left": 0, "last moment": ["moment", True]},
    session: {"left": 0, "last moment": ["moment", True]},
    files: {"listed": True, "data": DATA},
    proxy: {"failure": "navigation_failed", "served without it": 0, "data": DATA, "through it": True, "around it": 0},
    cycles: {"left": 0},
}
