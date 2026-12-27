"""Chrome's built-in AI as Google Chrome 159 shows it (row 37, WU-B2-22): availability before any click, then what a
trusted click (engine input, as a user's) gets from `create()` of LanguageModel, LanguageDetector and Translator.

Three device models: the test model (4 cores, 8 GB, a 4 GB GPU: below Gemini Nano's thresholds), the same with a 6 GB
GPU, and one with 16 GB and 8 cores (Chrome's CPU path). Every host gets TranslateKit and the en-es language pack in
its folder, as the service places them; Chrome's component installers find them there.

Pass: the weak device answers "unavailable" with Chrome's "not eligible" text; the capable ones answer "downloadable",
and a create request then waits for the download with progress starting at 0, after which the model is
"downloading"; LanguageDetector is "available" and detects French; Translator en-es is "downloadable", creates in
seconds and translates, then is "available", while en-fr stays "downloadable".

Usage: python engine/build/built_in_ai_check.py --out <folder> [--exe <chrome.exe>]
"""

from __future__ import annotations

import argparse
import copy
import json
import shutil
import sys
import time
from pathlib import Path

import common
import widevine_fetch
from engine_session import Pages
from lbc_host import Host, Route
from work_folder import work_folder

MODEL = common.ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
PROBE = common.ENGINE / "tests" / "built_in_ai" / "probe.html"
PROFILE = "00000000-0000-4000-8000-0000000a1c22"
TRANSLATE_KIT = "lbimbicckdokpoicboneldipejkhjgdg"
EN_ES_PACK = "gdlnbajieokkmdlodloaihlkadfnhngo"
NOT_ELIGIBLE = "NotSupportedError: The device is not eligible for running on-device model."


def components(folder: Path, chrome: str) -> Path:
    """TranslateKit and the en-es pack as `<folder>/TranslateKit/{lib,models/en_es}/<version>/`."""
    widevine_fetch.fetch(folder / "TranslateKit" / "lib", chrome, TRANSLATE_KIT)
    widevine_fetch.fetch(folder / "TranslateKit" / "models" / "en_es", chrome, EN_ES_PACK)
    return folder


def models() -> dict[str, dict]:
    weak = json.loads(MODEL.read_text(encoding="utf-8"))
    gpu = copy.deepcopy(weak)
    gpu["gpu"]["vram_mb"] = 6144
    cpu = copy.deepcopy(weak)
    cpu["device"]["memory_gb"], cpu["device"]["cpu"]["cores"] = 16, 8
    return {"weak": weak, "gpu": gpu, "cpu": cpu}


def run(exe: Path, model: dict, seed: Path, click: bool) -> list:
    """One host with the components in its folder: the load report and, after a trusted click, the click report."""
    work = work_folder("lb-ai-")
    shutil.copytree(seed, work / "host")
    pages, route = Pages({"/": PROBE.read_bytes()}), Route()
    host = Host(exe, work / "host", args=["--luzarix-window=offscreen", "--window-size=1280,800"], route=route)
    try:
        host.start()
        host.open(PROFILE, model, work / "user-data", [pages.url("/")], restore_session=False)
        page = host.wait_event("page.created", 30)["page"]["id"]
        if not pages.wait(1, 60) or not click:
            return pages.reports
        time.sleep(1)
        host.call("input.mouse", {"profile": PROFILE, "page": page,
                                  "event": {"action": "click", "x": 100, "y": 100, "button": "left", "click_count": 1}})
        pages.wait(2, 90)
        return pages.reports
    finally:
        host.stop()
        route.close()
        pages.close()
        shutil.rmtree(work, ignore_errors=True)


def phase(reports: list, name: str) -> dict:
    return next((r for r in reports if r.get("phase") == name), {})


def increasing_from_zero(progress: list) -> bool:
    return bool(progress) and progress[0] == 0 and all(a < b for a, b in zip(progress, progress[1:]))


def verdict(weak: list, gpu: list, cpu: list) -> dict[str, bool]:
    weak_load, weak_click = phase(weak, "load"), phase(weak, "click")
    gpu_load, gpu_click, cpu_load = phase(gpu, "load"), phase(gpu, "click"), phase(cpu, "load")
    before = weak_load.get("before", {})
    translator = weak_click.get("translator", {})
    return {
        "the weak device: LanguageModel and Summarizer unavailable":
            before.get("language_model") == "unavailable" and before.get("summarizer") == "unavailable",
        "the weak device: create() fails with Chrome's not-eligible text": weak_load.get("create_error") == NOT_ELIGIBLE,
        "the 6 GB GPU and the 16 GB CPU: LanguageModel and Summarizer downloadable": all(
            r.get("before", {}).get(api) == "downloadable" for r in (gpu_load, cpu_load)
            for api in ("language_model", "summarizer")),
        "a trusted click reaches the page": weak_click.get("trusted") is True and gpu_click.get("trusted") is True,
        "a downloadable model's create() waits for the download, progress from 0":
            gpu_click.get("language_model", {}).get("result") == "pending"
            and increasing_from_zero(gpu_click.get("language_model", {}).get("progress", [])),
        "after the click the model is downloading": gpu_click.get("after", {}).get("language_model") == "downloading",
        "LanguageDetector is available and creates at once with progress 0 and 1":
            before.get("detector") == "available" and weak_click.get("detector", {}).get("result") == "ok"
            and weak_click.get("detector", {}).get("progress") == [0, 1],
        "LanguageDetector detects French": (weak_click.get("detected") or {}).get("detectedLanguage") == "fr",
        "Translator en-es downloadable, then created in seconds and translating":
            before.get("translator_en_es") == "downloadable" and translator.get("result") == "ok"
            and translator.get("ms", 1e9) < 15000 and bool(weak_click.get("translated"))
            and weak_click.get("translated") != "Hello, how are you today?",
        "after it en-es is available and en-fr still downloadable":
            weak_click.get("after", {}).get("translator_en_es") == "available"
            and weak_click.get("after", {}).get("translator_en_fr") == "downloadable",
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--exe", type=Path, help="the engine (default: the dev build of the work root)")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args(argv)
    args.exe = args.exe or common.dev_exe()
    args.out.mkdir(parents=True, exist_ok=True)
    seed = components(args.out / "components", widevine_fetch.chrome_version(args.exe))
    variants = models()
    reports = {name: run(args.exe, model, seed, click=name != "cpu") for name, model in variants.items()}
    checks = verdict(reports["weak"], reports["gpu"], reports["cpu"])
    for name, passed in checks.items():
        print(f"{'ok  ' if passed else 'FAIL'} {name}")
    (args.out / "built_in_ai.json").write_text(json.dumps({"checks": checks, "reports": reports}, indent=1),
                                               encoding="utf-8")
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
