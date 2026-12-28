"""The checks of one run against the model and against the run without a model: values every context reports, native
signals that stay the engine's own, surfaces left native. `checks.surface` names the row of docs/reference/surfaces.md a check
belongs to (surfaces_report.py groups by it)."""

from __future__ import annotations

from surfaces_run import CONTEXTS, results

# navigator.keyboard.getLayoutMap() of the en-US model (and of any layout that cannot type ASCII, as in Chrome).
LATIN_KEYS = {"KeyQ": "q", "KeyW": "w", "KeyY": "y", "KeyZ": "z", "Semicolon": ";", "Quote": "'", "BracketLeft": "[",
              "Backquote": "`", "Digit1": "1", "Slash": "/"}


class Checks:
    def __init__(self) -> None:
        self.items: list[dict] = []
        # The row of docs/reference/surfaces.md the following checks belong to.
        self.surface = "harness"

    def expect(self, name: str, ok, detail=None) -> None:
        item = {"check": name, "surface": self.surface, "ok": bool(ok)}
        if not ok and detail is not None:
            item["detail"] = detail
        self.items.append(item)

    @property
    def failed(self) -> list[dict]:
        return [item for item in self.items if not item["ok"]]


def check_values(checks: Checks, label: str, run_: dict, exp: dict) -> None:
    for context in CONTEXTS:
        res = results(run_, context)
        checks.surface = "harness"
        checks.expect(f"{label}: {context} reported", res, sorted(run_["reports"]))
        if not res:
            continue
        ua, ch, tz = res["user_agent"], res["client_hints"] or {}, res["timezone"]
        checks.surface = "user_agent"
        checks.expect(f"{label}: {context} user agent", ua["user_agent"] == exp["user_agent"] and
                      ua["app_version"] == exp["app_version"] and ua["platform"] == exp["platform"], ua)
        high = ch.get("high", {})
        checks.surface = "client_hints"
        checks.expect(f"{label}: {context} client hints", ch.get("brands") == exp["brands"] and
                      ch.get("platform") == exp["ch_platform"] and ch.get("mobile") is False and
                      high.get("platformVersion") == exp["platform_version"] and
                      high.get("architecture") == exp["architecture"] and high.get("bitness") == exp["bitness"] and
                      high.get("fullVersionList") == exp["full_version_list"] and
                      high.get("uaFullVersion") == exp["full_version"] and high.get("model") == "" and
                      high.get("wow64") is False and high.get("formFactors") == ["Desktop"], ch)
        checks.surface = "hardware"
        checks.expect(f"{label}: {context} hardware concurrency",
                      res["hardware"]["hardware_concurrency"] == exp["hardware_concurrency"], res["hardware"])
        locale = res.get("locale") or {}
        checks.surface = "locale"
        checks.expect(f"{label}: {context} languages and default locale", locale.get("languages") == exp["languages"]
                      and locale.get("language") == exp["languages"][0] and locale.get("intl") == exp["languages"][0],
                      locale)
        offsets = exp["timezone_offsets"]
        checks.surface = "timezone"
        checks.expect(f"{label}: {context} time zone", tz["zone"] == exp["timezone"] and
                      (offsets is None or [tz["january"], tz["july"]] == list(offsets)) and
                      tz["document_clock"] == 0, tz)
        checks.surface = "webgl"
        for kind, gl in res["webgl"].items():
            if gl is not None:
                checks.expect(f"{label}: {context} {kind} strings", gl["unmasked_vendor"] == exp["webgl_vendor"] and
                              gl["unmasked_renderer"] == exp["webgl_renderer"], gl)
        integrity = dict(res["integrity"])
        checks.surface = "integrity"
        checks.expect(f"{label}: {context} API stays native", integrity.pop("navigator_own_properties") == 0 and
                      all(v is True for v in integrity.values()), integrity)
    checks.surface = "battery"
    checks.expect(f"{label}: main battery", results(run_, "main").get("battery") == exp["battery"],
                  results(run_, "main").get("battery"))
    keyboard = results(run_, "main").get("keyboard") or {}
    checks.surface = "keyboard"
    layout = exp.get("keyboard_keys") or LATIN_KEYS
    checks.expect(f"{label}: main keyboard layout map", keyboard.get("keys") == {code: layout.get(code) for code in LATIN_KEYS}, keyboard)
    first = run_["reports"].get("main", {}).get("first", {})
    checks.surface = "harness"
    checks.expect(f"{label}: first script of the first page", first == {
        "hardware_concurrency": exp["hardware_concurrency"], "timezone": exp["timezone"],
        "user_agent": exp["user_agent"]}, first)


def check_native(checks: Checks, stock: dict, model_run: dict, exp: dict) -> None:
    for context in CONTEXTS:
        base, mine = results(stock, context), results(model_run, context)
        if not base or not mine:
            continue
        checks.surface = "wasm"
        checks.expect(f"native {context}: WebAssembly features unchanged", base["wasm"] == mine["wasm"], mine["wasm"])
        checks.surface = "math"
        checks.expect(f"native {context}: Math bits unchanged", base["math"] == mine["math"], mine["math"])
        for surface in ("permissions", "plugins", "automation_signals", "native_theme"):
            checks.surface = surface
            checks.expect(f"native {context}: {surface} unchanged", base.get(surface) == mine.get(surface),
                          [base.get(surface), mine.get(surface)])
        checks.surface = "automation_signals"
        if context.startswith(("main", "iframe")):
            checks.expect(f"{context}: navigator.webdriver is false",
                          (mine.get("automation_signals") or {}).get("webdriver") is False,
                          mine.get("automation_signals"))
        relaxed = (mine["wasm"] or {}).get("relaxed") or {}
        checks.surface = "wasm"
        checks.expect(f"native {context}: relaxed SIMD fits the claimed architecture",
                      relaxed.get("arch") == exp["architecture"], relaxed)
        checks.surface = "gpu_behaviour"
        checks.expect(f"native {context}: WebGL output unchanged",
                      base["gpu_behaviour"]["webgl_output"] == mine["gpu_behaviour"]["webgl_output"],
                      mine["gpu_behaviour"]["webgl_output"])
    host = results(stock, "main")
    host_gl = (host.get("webgl") or {}).get("webgl") or {}
    checks.surface = "webgl"
    # On a computer without a graphics card (a CI runner) Windows draws in its place: no vendor to compare with.
    drawn_by_windows = "Basic Render Driver" in (host_gl.get("unmasked_renderer") or "")
    checks.expect("claimed GPU of the host GPU's vendor",
                  not host_gl or drawn_by_windows or host_gl.get("unmasked_vendor") == exp["webgl_vendor"], host_gl)
    checks.surface = "webgpu"
    host_gpu = (host.get("webgpu") or {}).get("info", {})
    checks.expect("claimed WebGPU adapter of the host GPU's vendor",
                  not host_gpu or host_gpu.get("vendor") == exp["webgpu_vendor"], host_gpu)
    checks.surface = "hardware"
    host_cores = host.get("hardware", {}).get("hardware_concurrency", 0)
    checks.expect("claimed cores within the host's", exp["hardware_concurrency"] <= host_cores, host_cores)


def check_disabled(checks: Checks, stock: dict, disabled: dict) -> None:
    for context in CONTEXTS:
        base, mine = results(stock, context), results(disabled, context)
        for surface in ["user_agent", "client_hints", "hardware", "timezone", "webgl"]:
            checks.surface = surface
            checks.expect(f"disabled {context}: {surface} native", base.get(surface) == mine.get(surface),
                          [base.get(surface), mine.get(surface)])
