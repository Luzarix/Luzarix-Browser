"""Rows 8, 9 and 34 expectations: limits never above the host's, lists as the set says, enforced limits."""

from __future__ import annotations

import json
import re
from pathlib import Path

import surfaces_gpu as gpu

ENGINE = Path(__file__).resolve().parents[2]
MODEL = ENGINE / "tests" / "surfaces" / "models" / "windows10-gtx1650.json"
CORE_TABLE = ENGINE / "src" / "luzarix" / "core" / "gpu" / "webgl_parameters.cc"


class Checks:
    def __init__(self):
        self.items = []

    def expect(self, name, ok, detail=None):
        self.items.append((name, bool(ok)))


def test_limits_are_the_sets_where_lower_and_the_hosts_elsewhere():
    view = {"parameters": {"MAX_TEXTURE_SIZE": 8192, "MAX_RENDERBUFFER_SIZE": 32768,
                           "ALIASED_POINT_SIZE_RANGE": [2, 512], "MIN_PROGRAM_TEXEL_OFFSET": -4, "VERSION": "x"}}
    stock = {"MAX_TEXTURE_SIZE": 16384, "MAX_RENDERBUFFER_SIZE": 16384, "ALIASED_POINT_SIZE_RANGE": [1, 1024],
             "MIN_PROGRAM_TEXEL_OFFSET": -8, "VERSION": "WebGL 2.0", "SAMPLES": 4}
    assert gpu.expected_parameters(view, stock) == {
        "MAX_TEXTURE_SIZE": 8192, "MAX_RENDERBUFFER_SIZE": 16384, "ALIASED_POINT_SIZE_RANGE": [2, 512],
        "MIN_PROGRAM_TEXEL_OFFSET": -4, "VERSION": "WebGL 2.0", "SAMPLES": 4}


def test_lists_keep_chromes_order_and_drop_what_the_set_leaves_out():
    stock = {"parameters": {}, "extensions": ["B", "A", "C"], "precisions": {"VERTEX/LOW_FLOAT": [127, 127, 23]},
             "samples": {"RGBA8": [8, 4, 2]}, "attributes": {"alpha": True}}
    view = {"parameters": {}, "extensions": ["A", "B", "D"], "shader_precision": {"VERTEX/LOW_FLOAT": [15, 15, 10]}}
    out = gpu.expected_webgl(view, stock)
    assert out["extensions"] == ["B", "A"]
    assert out["precisions"] == {"VERTEX/LOW_FLOAT": [15, 15, 10]}
    assert out["samples"] == {"RGBA8": [8, 4, 2]}
    assert out["attributes"] == {"alpha": True}


def test_no_format_has_more_samples_than_the_set():
    stock = {"parameters": {"MAX_SAMPLES": 16}, "extensions": [], "precisions": {}, "attributes": {},
             "samples": {"RGBA8": [16, 8, 4, 2], "RGB565": [4, 2]}}
    view = {"parameters": {"MAX_SAMPLES": 8}, "extensions": []}
    assert gpu.expected_webgl(view, stock)["samples"] == {"RGBA8": [8, 4, 2], "RGB565": [4, 2]}
    assert gpu.expected_webgl(None, stock) == stock


def test_webgpu_adapter_follows_the_set_within_the_host():
    view = {"vendor": "nvidia", "architecture": "turing", "features": ["a", "c"],
            "limits": {"maxBufferSize": 1 << 30, "minUniformBufferOffsetAlignment": 64, "maxBindGroups": 8}}
    stock = {"info": {"vendor": "nvidia", "architecture": "ampere", "device": "", "description": ""},
             "features": ["a", "b", "c"], "limits": {"maxBufferSize": 1 << 31, "minUniformBufferOffsetAlignment": 256,
                                                    "maxBindGroups": 4, "maxVertexBuffers": 8}}
    assert gpu.expected_webgpu(view, stock) == {
        "info": {"vendor": "nvidia", "architecture": "turing", "device": "", "description": ""},
        "features": ["a", "c"],
        "limits": {"maxBufferSize": 1 << 30, "minUniformBufferOffsetAlignment": 256, "maxBindGroups": 4,
                   "maxVertexBuffers": 8}}
    assert gpu.expected_webgpu(None, stock) == stock


def test_behaviour_needs_every_limit_enforced_and_nothing_hidden_available():
    behaviour = {"webgl_limits": {"texture": [0x501, 0], "renderbuffer": [0x501, 0], "vertex_attrib": [0x501, 0],
                                  "texture_unit": [0x500, 0], "unlisted_available": [], "listed_missing": [],
                                  "hidden_enum": [None, 0x500]},
                 "webgl2_limits": None,
                 "webgpu_limits": {"above": "OperationError", "below_alignment": "OperationError",
                                   "hidden_features": {"shader-f16": "TypeError"}}}
    run = {"reports": {"main": {"results": {"gpu_behaviour": behaviour}}}}
    checks = Checks()
    gpu.check_gpu_behaviour(checks, "m", run)
    assert checks.items and all(ok for _, ok in checks.items)
    behaviour["webgl_limits"]["texture"] = [0, 0]
    behaviour["webgpu_limits"]["hidden_features"]["shader-f16"] = None
    checks = Checks()
    gpu.check_gpu_behaviour(checks, "m", run)
    assert sorted(name for name, ok in checks.items if not ok) == [
        "m: main WebGPU features as listed", "m: main webgl_limits texture enforced"]


def test_reduced_set_is_below_the_test_model():
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    reduced = gpu.reduced_gpu(model)
    assert reduced["gpu"]["webgl"]["parameters"]["MAX_TEXTURE_SIZE"] < model["gpu"]["webgl"]["parameters"][
        "MAX_TEXTURE_SIZE"]
    assert "shader-f16" not in reduced["gpu"]["webgpu"]["features"]
    assert "shader-f16" in model["gpu"]["webgpu"]["features"]


def test_python_orders_match_the_engines_table():
    """Every claimable limit of the engine is a limit here, with the same direction, and the reverse."""
    table = re.findall(r'\{"([A-Z0-9_]+)", 0x[0-9A-F]+, (\d), (kHigher|kLower),\s*(kHigher|kLower)\}',
                       CORE_TABLE.read_text(encoding="utf-8"))
    assert len(table) == 43
    for name, count, first, second in table:
        order = ("higher" if first == "kHigher" else "lower",
                 "higher" if second == "kHigher" else "lower")[:int(count)]
        assert gpu.webgl_order(name) == order, name
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    names = {name for kind in ("webgl", "webgl2") for name in model["gpu"][kind]["parameters"]}
    engine = {name for name, *_ in table}
    assert {n for n in names if gpu.webgl_order(n)} <= engine


def test_webgl_readback_is_chromes_own_under_every_model():
    def run(sha, repeat_equal=True):
        return {"reports": {"main": {"results": {"webgl_readback": {"sha": sha, "repeat_equal": repeat_equal,
                                                                    "partial_pixels": 30}}}}}
    checks = Checks()
    gpu.check_webgl_readback(checks, run("s"), {"model A": run("s"), "model B": run("s")})
    assert checks.items and all(ok for _, ok in checks.items)
    checks = Checks()
    gpu.check_webgl_readback(checks, run("s"), {"model A": run("a"), "model B": run("s", repeat_equal=False)})
    assert sorted(name for name, ok in checks.items if not ok) == [
        "webgl read-back model A main: Chrome's own pixels", "webgl read-back model B main: two reads agree"]
