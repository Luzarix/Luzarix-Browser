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
disabled surfaces report Chrome's own values; the position is the model's (surfaces_geolocation.py); lie detectors and
timers see what they see without a model (surfaces_lies.py). The surface report of the model (surfaces_report.py) goes
into the same folder as report.json and report.html.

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
import surfaces_report
from surfaces_run import CONTEXTS, SIX, SURFACES, first_scaling, results, run, strip_pixels
from surfaces_storage import check_quota
from surfaces_audio import check_audio, other_audio
from surfaces_rects import check_client_rects
from surfaces_canvas import check_canvas
from surfaces_fonts import check_fonts
from surfaces_voices import check_voices
from surfaces_media import check_media_devices, without_cameras
from surfaces_media_caps import check_media_capabilities
from surfaces_geolocation import check_geolocation, run_geolocation, with_position
from surfaces_lies import check_lies, check_timers
from surfaces_gpu import check_gpu_behaviour, check_gpu_values, check_webgl_readback, reduced_gpu
from surfaces_expect import expected
from surfaces_values import Checks, check_disabled, check_native, check_values
from surfaces_headers import check_headers
from surfaces_hardware import check_hardware, check_scaling, navigator_device_memory
from surfaces_native import check_chrome_values
from surfaces_screen import TOUCH_LAPTOP, check_page, without_screen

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
    check_scaling(checks, "model A", first, model_a, lambda: run(args.exe, model_a, scaling=True))
    check_page(checks, "model A", first, model_a)
    check_page(checks, "model A with 4 GB", small, model_small)
    check_chrome_values(checks, "model A", first)
    quota = check_quota(checks, args.exe, model_a)
    check_disabled(checks, stock, disabled)
    check_fonts(checks, CONTEXTS, stock, first, disabled, model_a)
    check_voices(checks, stock, first, disabled, model_a)
    check_media_devices(checks, stock, [("model A", first, model_a), ("model B", other_seed, model_b)], disabled)
    check_media_capabilities(checks, stock, first)
    for label, r in [("model A", first), ("model B", other_seed)]:
        check_lies(checks, label, stock, r)
        check_timers(checks, label, stock, r)
    positioned = with_position(model_a)
    position = run_geolocation(args.exe, positioned)
    check_geolocation(checks, positioned, position)
    checks.surface = "harness"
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
    about = {"model": "engine/tests/surfaces/models/windows10-gtx1650.json (with model B and variants)",
             "engine": str(args.exe.name), "engine version": common.Pins.read().chromium}
    report = surfaces_report.build(positioned, exp, first, checks.items, {"geolocation": position}, about)
    surfaces_report.write(report, args.out)
    print(json.dumps({k: summary[k] for k in ("passed", "failed", "moved_pixels", "scaling")}, indent=1))
    return 1 if checks.failed else 0



if __name__ == "__main__":
    sys.exit(main())
