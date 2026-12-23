"""Device model delivery and the first surfaces (WU-A-06). The pages of engine/tests/surfaces/ run every probe in the
main frame, a same-origin and a cross-site iframe (another renderer process), a dedicated, a shared and a service
worker. The engine runs offscreen on fresh profiles: without a model (Chrome's own values), twice with model A, once
with model B (another seed), once with model A and the six surfaces left native (diagnostics.disabled_surfaces), once
with model A at 4 GB (a lower JavaScript heap limit) — the models over `lbc/1` `contexts.open`, as the service sends them — and once with model A in the development variable,
which must give the same values (surfaces_run.py).

Checks: every context reports the model's user agent, Client Hints, hardware concurrency and device memory, time
zone and WebGL strings, already in the first script of the first page and in request headers; the JavaScript heap
limit and worker scaling follow the model's memory and cores (surfaces_hardware.py); screen, window, touch and media
features follow the model (surfaces_screen.py; the 4 GB model also has a touch screen, a second screen, a window and
an HDR P3 display); Network Information, permissions, plugins, window.chrome and the settings a page can notice are
Chrome's own (surfaces_native.py);
the API functions stay native;
nothing changes after rendering (ADR 0010): canvas read-backs agree with each other and with what was drawn (pixels
painted one by one read back exactly, getImageData equals the decoded PNG), the same across runs, contexts and seeds;
WebGL limits, extensions and precisions and the WebGPU adapter follow the GPU set, never above the host's, and are
enforced (surfaces_gpu.py; model B claims a smaller GPU) while readPixels() returns Chrome's own pixels; the audio
output follows the model while offline renders stay Chrome's own (surfaces_audio.py; model B has another output);
client rects are Chrome's own (surfaces_rects.py); native signals (WebAssembly, WebGL output) stay the engine's own;
disabled surfaces report Chrome's own values.

Usage: python engine/build/surfaces_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import base64
import copy
import json
import sys
from pathlib import Path

import common
from surfaces_run import CONTEXTS, SURFACES, first_scaling, results, run, strip_pixels
from surfaces_storage import check_quota
from surfaces_audio import check_audio, other_audio
from surfaces_rects import check_client_rects
from surfaces_canvas import check_canvas
from surfaces_fonts import check_fonts
from surfaces_voices import check_voices
from surfaces_media import check_media_devices, without_cameras
from surfaces_media_caps import check_media_capabilities
from surfaces_gpu import check_gpu_behaviour, check_gpu_values, check_webgl_readback, reduced_gpu
from surfaces_expect import expected
from surfaces_headers import check_headers
from surfaces_hardware import check_hardware, check_scaling, navigator_device_memory
from surfaces_native import check_chrome_values
from surfaces_screen import TOUCH_LAPTOP, check_page, without_screen

# navigator.keyboard.getLayoutMap() of the en-US model (and of any layout that cannot type ASCII, as in Chrome).
LATIN_KEYS = {"KeyQ": "q", "KeyW": "w", "KeyY": "y", "KeyZ": "z", "Semicolon": ";", "Quote": "'", "BracketLeft": "[",
              "Backquote": "`", "Digit1": "1", "Slash": "/"}
SIX = ["user_agent", "client_hints", "hardware", "timezone", "webgl", "canvas"]


class Checks:
    def __init__(self) -> None:
        self.items: list[dict] = []

    def expect(self, name: str, ok, detail=None) -> None:
        item = {"check": name, "ok": bool(ok)}
        if not ok and detail is not None:
            item["detail"] = detail
        self.items.append(item)

    @property
    def failed(self) -> list[dict]:
        return [item for item in self.items if not item["ok"]]


def check_values(checks: Checks, label: str, run_: dict, exp: dict) -> None:
    for context in CONTEXTS:
        res = results(run_, context)
        checks.expect(f"{label}: {context} reported", res, sorted(run_["reports"]))
        if not res:
            continue
        ua, ch, tz = res["user_agent"], res["client_hints"] or {}, res["timezone"]
        checks.expect(f"{label}: {context} user agent", ua["user_agent"] == exp["user_agent"] and
                      ua["app_version"] == exp["app_version"] and ua["platform"] == exp["platform"], ua)
        high = ch.get("high", {})
        checks.expect(f"{label}: {context} client hints", ch.get("brands") == exp["brands"] and
                      ch.get("platform") == exp["ch_platform"] and ch.get("mobile") is False and
                      high.get("platformVersion") == exp["platform_version"] and
                      high.get("architecture") == exp["architecture"] and high.get("bitness") == exp["bitness"] and
                      high.get("fullVersionList") == exp["full_version_list"] and
                      high.get("uaFullVersion") == exp["full_version"] and high.get("model") == "" and
                      high.get("wow64") is False and high.get("formFactors") == ["Desktop"], ch)
        checks.expect(f"{label}: {context} hardware concurrency",
                      res["hardware"]["hardware_concurrency"] == exp["hardware_concurrency"], res["hardware"])
        locale = res.get("locale") or {}
        checks.expect(f"{label}: {context} languages and default locale", locale.get("languages") == exp["languages"]
                      and locale.get("language") == exp["languages"][0] and locale.get("intl") == exp["languages"][0],
                      locale)
        offsets = exp["timezone_offsets"]
        checks.expect(f"{label}: {context} time zone", tz["zone"] == exp["timezone"] and
                      (offsets is None or [tz["january"], tz["july"]] == list(offsets)), tz)
        for kind, gl in res["webgl"].items():
            if gl is not None:
                checks.expect(f"{label}: {context} {kind} strings", gl["unmasked_vendor"] == exp["webgl_vendor"] and
                              gl["unmasked_renderer"] == exp["webgl_renderer"], gl)
        integrity = dict(res["integrity"])
        checks.expect(f"{label}: {context} API stays native", integrity.pop("navigator_own_properties") == 0 and
                      all(v is True for v in integrity.values()), integrity)
    checks.expect(f"{label}: main battery", results(run_, "main").get("battery") == exp["battery"],
                  results(run_, "main").get("battery"))
    keyboard = results(run_, "main").get("keyboard") or {}
    checks.expect(f"{label}: main keyboard layout map", keyboard.get("keys") == LATIN_KEYS, keyboard)
    first = run_["reports"].get("main", {}).get("first", {})
    checks.expect(f"{label}: first script of the first page", first == {
        "hardware_concurrency": exp["hardware_concurrency"], "timezone": exp["timezone"],
        "user_agent": exp["user_agent"]}, first)


def check_native(checks: Checks, stock: dict, model_run: dict, exp: dict) -> None:
    for context in CONTEXTS:
        base, mine = results(stock, context), results(model_run, context)
        if not base or not mine:
            continue
        checks.expect(f"native {context}: WebAssembly features unchanged", base["wasm"] == mine["wasm"], mine["wasm"])
        checks.expect(f"native {context}: Math bits unchanged", base["math"] == mine["math"], mine["math"])
        for surface in ("permissions", "plugins", "automation_signals", "native_theme"):
            checks.expect(f"native {context}: {surface} unchanged", base.get(surface) == mine.get(surface),
                          [base.get(surface), mine.get(surface)])
        if context.startswith(("main", "iframe")):
            checks.expect(f"{context}: navigator.webdriver is false",
                          (mine.get("automation_signals") or {}).get("webdriver") is False,
                          mine.get("automation_signals"))
        relaxed = (mine["wasm"] or {}).get("relaxed") or {}
        checks.expect(f"native {context}: relaxed SIMD fits the claimed architecture",
                      relaxed.get("arch") == exp["architecture"], relaxed)
        checks.expect(f"native {context}: WebGL output unchanged",
                      base["gpu_behaviour"]["webgl_output"] == mine["gpu_behaviour"]["webgl_output"],
                      mine["gpu_behaviour"]["webgl_output"])
    host = results(stock, "main")
    host_gl = (host.get("webgl") or {}).get("webgl") or {}
    # A computer without a GPU (a CI runner) shows no WebGL of its own: nothing to compare with.
    checks.expect("claimed GPU of the host GPU's vendor",
                  not host_gl or host_gl.get("unmasked_vendor") == exp["webgl_vendor"], host_gl)
    host_gpu = (host.get("webgpu") or {}).get("info", {})
    checks.expect("claimed WebGPU adapter of the host GPU's vendor",
                  not host_gpu or host_gpu.get("vendor") == exp["webgpu_vendor"], host_gpu)
    host_cores = host.get("hardware", {}).get("hardware_concurrency", 0)
    checks.expect("claimed cores within the host's", exp["hardware_concurrency"] <= host_cores, host_cores)


def check_disabled(checks: Checks, stock: dict, disabled: dict) -> None:
    for context in CONTEXTS:
        base, mine = results(stock, context), results(disabled, context)
        for surface in ["user_agent", "client_hints", "hardware", "timezone", "webgl"]:
            checks.expect(f"disabled {context}: {surface} native", base.get(surface) == mine.get(surface),
                          [base.get(surface), mine.get(surface)])


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    model_a = json.loads((SURFACES / "models" / "windows10-gtx1650.json").read_text(encoding="utf-8"))
    model_b = copy.deepcopy(model_a)
    model_b["noise"]["seed"] = base64.b64encode(bytes(range(101, 133))).decode()
    # A GPU set below the host's, another audio output, no cameras.
    model_b = without_cameras(other_audio(reduced_gpu(model_b)))
    model_off = copy.deepcopy(model_a)
    model_off["disabled_surfaces"] = SIX + ["fonts", "voices", "media_devices"]
    # 8 GB already give a 64-bit Chrome the largest heap; a smaller model shows the limit going down.
    model_small = copy.deepcopy(model_a)
    model_small["device"]["memory_gb"] = 4
    model_small["device"].update(TOUCH_LAPTOP)
    exp = expected(model_a, common.Pins.read().chromium)
    exp["device_memory"] = navigator_device_memory(model_a["device"]["memory_gb"])
    exp["webgpu_vendor"] = model_a["gpu"]["webgpu"]["vendor"]
    stock = run(args.exe, None, scaling=True)
    first = run(args.exe, model_a, scaling=True)
    again = run(args.exe, model_a)
    other_seed = run(args.exe, model_b)
    disabled = run(args.exe, model_off)
    small = run(args.exe, model_small)
    by_variable = run(args.exe, model_a, via="env")
    checks = Checks()
    for label, r, model in [("model A", first, model_a), ("model A again", again, model_a),
                            ("model B", other_seed, model_b)]:
        check_values(checks, label, r, exp)
        check_headers(checks, label, r, stock, exp)
        check_gpu_values(checks, label, r, stock, model)
    for label, r in [("no model", stock), ("model A", first), ("model B", other_seed)]:
        check_gpu_behaviour(checks, label, r)
    moved = check_canvas(checks, stock, first, again, other_seed, disabled)
    check_webgl_readback(checks, stock, {"model A": first, "model A again": again, "model B": other_seed,
                                         "disabled": disabled})
    check_audio(checks, stock, {"model A": (first, model_a), "model B": (other_seed, model_b)})
    check_client_rects(checks, stock, {"model A": first, "model B": other_seed})
    check_native(checks, stock, first, exp)
    check_hardware(checks, CONTEXTS, "model A", first, stock, model_a)
    check_hardware(checks, CONTEXTS, "model A with 4 GB", small, stock, model_small)
    check_scaling(checks, "model A", first, model_a)
    check_page(checks, "model A", first, model_a)
    check_page(checks, "model A with 4 GB", small, model_small)
    check_chrome_values(checks, "model A", first)
    quota = check_quota(checks, args.exe, model_a)
    check_disabled(checks, stock, disabled)
    check_fonts(checks, CONTEXTS, stock, first, disabled, model_a)
    check_voices(checks, stock, first, disabled, model_a)
    check_media_devices(checks, stock, [("model A", first, model_a), ("model B", other_seed, model_b)], disabled)
    check_media_capabilities(checks, stock, first)
    for context in CONTEXTS:
        mine = without_screen(strip_pixels(results(first, context)))
        other = without_screen(strip_pixels(results(by_variable, context)))
        # An official engine ignores the variable: the model's own surfaces are Chrome's (other values, such as
        # timings, differ between any two runs).
        stock_values = strip_pixels(results(stock, context))
        ignored = all(other.get(surface) == stock_values.get(surface) for surface in SIX)
        checks.expect(f"model A: {context} the same over lbc/1 as in the variable (development) or the variable "
                      f"ignored (official)", mine == other or ignored, [other, mine])
    summary = {"passed": len(checks.items) - len(checks.failed), "failed": checks.failed, "moved_pixels": moved,
               "scaling": {"stock": first_scaling(stock), "model": first_scaling(first)}, "quota": quota,
               "stock_main": strip_pixels(results(stock, "main")), "model_main": strip_pixels(results(first, "main"))}
    (args.out / "surfaces.json").write_text(json.dumps({**summary, "checks": checks.items}, indent=1),
                                            encoding="utf-8")
    print(json.dumps({k: summary[k] for k in ("passed", "failed", "moved_pixels", "scaling")}, indent=1))
    return 1 if checks.failed else 0



if __name__ == "__main__":
    sys.exit(main())
