"""Engine runs of the surface pages (engine/tests/surfaces): the pages served on two origins, the engine started
without a model, with a model over `lbc/1` (the service's way) or in the development variable."""

from __future__ import annotations

import copy
import json
from pathlib import Path

import common
from engine_session import Pages, Session
from lbc_host import Host, Route
from work_folder import work_folder

SURFACES = common.ENGINE / "tests" / "surfaces"
CONTEXTS = ["main", "iframe-same", "iframe-cross", "dedicated", "shared", "service"]
SIX = ["user_agent", "client_hints", "hardware", "timezone", "webgl", "canvas"]
ARGS = ["--luzarix-window=offscreen", "--window-size=1280,800", "--do-not-de-elevate"]
PROFILE = "00000000-0000-4000-8000-00000000b215"
# How long a run waits for every context's report. The main page and its same-origin frame share one renderer thread,
# so the frame reports last; on a busy computer that took over two minutes once. A run ends as soon as all reported.
REPORT_WAIT_S = 300
ACCEPT_CH = ("Sec-CH-UA-Platform-Version, Sec-CH-UA-Full-Version-List, Sec-CH-UA-Arch, Sec-CH-UA-Bitness, "
             "Sec-CH-Device-Memory, Device-Memory")


def served_pages(more: tuple[Path, ...] = ()) -> dict[str, bytes]:
    """The pages of a run with every surface's probe (and those of `more`) in one bundle."""
    harness = SURFACES / "harness"
    probes = [p / "probe.js" for p in sorted(SURFACES.iterdir()) if (p / "probe.js").exists()] + list(more)
    bundle = b"\n".join([(harness / "run.js").read_bytes(), *(p.read_bytes() for p in probes)])
    pages = {f"/{name}": (harness / name).read_bytes()
             for name in ["page.html", "frame.html", "worker.js", "shared.js", "sw.js", "scaling.js"]}
    pages["/probes.js"] = bundle
    return pages


def driver_env(model: dict) -> dict[str, str]:
    """What the service sets on the host of a model with a graphics driver setting (ADR 0012; with WebGL left native
    the host's own driver decides): `EngineModel::host_anisotropy`."""
    driver = model["device"].get("graphics_driver")
    if not driver or "webgl" in (model.get("disabled_surfaces") or []):
        return {}
    return {"LUZARIX_ANISOTROPIC_FILTERING": driver["anisotropic_filtering"].lstrip("x")}


def run(exe: Path, model: dict | None, scaling: bool = False, via: str = "lbc", switches: tuple[str, ...] = ()) -> dict:
    """One engine run: without a model (Chrome's own values, under `switches` when given), or with `model` delivered over `lbc/1`
    `contexts.open` on a gateway route (`lbc`, the service's way) or in the development variable (`env`, which an
    official engine ignores)."""
    server = Pages(served_pages(), headers={"/page.html": {"Accept-CH": ACCEPT_CH}})
    other = f"http://localhost:{server.server.server_port}"
    url = server.url(f"/page.html?other={other}" + ("&scaling=1" if scaling else ""))
    expected_reports = len(CONTEXTS) + (1 if scaling else 0)
    try:
        if model and via == "lbc":
            route = Route()
            # A model with its own window places it; `--window-size` would override it (as for Chrome itself).
            args = ARGS[:1] if model["device"].get("window") else ARGS[:2]
            host = Host(exe, work_folder("lb-surfaces-"), args=args, env=driver_env(model),
                        route=route)
            try:
                host.start()
                host.open(PROFILE, model, host.profile_dir, [url], restore_session=False)
                server.wait(expected_reports, REPORT_WAIT_S)
            finally:
                host.stop()
                route.close()
        else:
            session = Session(exe, [*ARGS, *switches], env={"LUZARIX_DEVICE_MODEL": json.dumps(model)} if model else None)
            try:
                session.start(url)
                server.wait(expected_reports, REPORT_WAIT_S)
            finally:
                session.stop()
    finally:
        tell_missing(server)
        server.close()
    return {"reports": {r["context"]: r for r in server.reports}, "requests": server.requests}


def tell_missing(server: Pages) -> None:
    """Which contexts never reported, and what the engine asked for (a worker's own error is among it)."""
    if missing := sorted(set(CONTEXTS) - {r["context"] for r in server.reports}):
        print(f"no report of {missing}; asked for {sorted({r['path'] for r in server.requests})}", flush=True)


def results(run_: dict, context: str) -> dict:
    return run_["reports"].get(context, {}).get("results", {})


def first_scaling(run_: dict) -> list:
    return run_["reports"].get("scaling", {}).get("results", [])


def strip_pixels(res: dict) -> dict:
    res = copy.deepcopy(res)
    for part in (res.get("canvas") or {}).values():
        if isinstance(part, dict):
            part.pop("pixels", None)
            part.pop("png", None)
    return res

