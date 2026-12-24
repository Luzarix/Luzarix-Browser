"""The verdict of the texture filtering check on reports made by hand: a driver's level that acts as ADR 0012 says, and
each way it can go wrong."""

from __future__ import annotations

import copy

import pytest
import texture_filtering_check as check

SCENES = (*check.FOLLOWS, *check.KEPT)


def pictures(level: str | None) -> dict[str, str]:
    """A picture is named by its scene and, where the sampler follows a level, by the level."""
    return {scene: f"{scene} {level}" if level and scene in check.FOLLOWS else scene for scene in SCENES}


def webgl(level: str | None) -> dict:
    drawn = pictures(level)
    return {"pictures": drawn, "asked": {asked: pictures(level or asked) for asked in ("2", "4", "8", "16")},
            "reads": dict.fromkeys(("read_pixels", "draw_image", "png"), drawn["single"]),
            "answers": {"samples": 4, "max_anisotropy": 16}, "error": 0,
            "renderer": "ANGLE (NVIDIA, Some GPU Direct3D11 vs_5_0 ps_5_0, D3D11)"}


def report(level: str | None) -> dict:
    context = {"webgl": webgl(level), "webgl2": webgl(level), "canvas": {"exact": "canvas"},
               "webgpu": {"pictures": {"single": f"gpu {level}", "nearest": "gpu nearest"},
                          "asked": {asked: f"gpu {asked}" for asked in ("2", "4", "8", "16")}}}
    return {name: copy.deepcopy(context) for name in check.CONTEXTS}


def reports() -> dict[str, dict | None]:
    levels = {"default": None, "x8": "8", "x8 again": "8", "x16": "16", "native": None}
    return {name: report(level) for name, level in levels.items()}


def failed(runs: dict[str, dict | None], refused: str = "not_supported") -> list[str]:
    return [name for name, passed in check.verdict(runs, refused).items() if not passed]


def test_a_driver_s_level_passes():
    assert set(check.RUNS) == set(reports())
    assert failed(reports()) == []


def test_a_level_that_does_nothing_fails():
    runs = reports()
    runs["x16"] = report(None)
    assert "x16: webgl: draws other pictures than the default" in failed(runs)


@pytest.mark.parametrize(("spoil", "name"), [
    (lambda run: run["window"]["webgl"]["pictures"].update(triangle="other"), "x8: webgl: every other picture stays"),
    (lambda run: run["window"]["webgl2"]["answers"].update(samples=8), "x8: webgl2: every answer stays"),
    (lambda run: run["window"]["webgl"]["reads"].update(png="other"), "x8: readPixels, drawImage and PNG agree"),
    (lambda run: run["worker"]["webgl"]["pictures"].update(single="other"),
     "x8: the window, a frame and a worker draw alike"),
    (lambda run: run["window"]["webgl2"]["pictures"].update(single="other"), "x8: WebGL 1 and WebGL 2 draw alike"),
    (lambda run: run["window"]["webgpu"]["pictures"].update(single="gpu None"),
     "x8: webgpu: draws what a page gets by asking for the level"),
])
def test_every_contradiction_is_found(spoil, name):
    runs = reports()
    spoil(runs["x8"])
    assert name in failed(runs)


def test_without_a_gpu_only_the_refusal_counts():
    runs = reports()
    for run in runs.values():
        for context in run.values():
            context["webgl"] = context["webgl2"] = None
    assert failed(runs) == []
    assert failed(runs, "") == ["a host refuses a profile of another level"]


def test_a_page_that_never_reported_fails():
    runs = reports()
    runs["x8"] = None
    assert failed(runs) == ["x8: the page reported"]


def test_the_host_starts_with_the_level_of_its_model():
    assert check.host_env(None) == {}
    assert check.host_env(8) == {check.VARIABLE: "8"}
    assert check.model_with(8, False)["device"]["graphics_driver"] == {"anisotropic_filtering": "x8"}
    assert "graphics_driver" not in check.model_with(None, False)["device"]
