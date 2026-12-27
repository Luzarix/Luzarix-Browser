"""Expectations of the GPU surfaces (rows 8, 9 and 34) for surfaces_check.py: every limit a GPU set names is
reported as the set's value where it is no better than the real GPU's (the run without a model), the real one
elsewhere; extensions and features are the real ones the set lists, in Chrome's order; reported limits are
enforced and what is left out is unavailable."""

from __future__ import annotations

import copy

from surfaces_run import CONTEXTS, results

HIGHER, LOWER = "higher", "lower"
# The claimable WebGL limits (engine/src/luzarix/core/gpu/webgl_parameters.cc): how each number grows on a better
# GPU. Absent names (strings, framebuffer bits, samples) stay Chrome's own.
WEBGL_LIMITS = {
    "ALIASED_LINE_WIDTH_RANGE": (LOWER, HIGHER), "ALIASED_POINT_SIZE_RANGE": (LOWER, HIGHER),
    "MAX_VIEWPORT_DIMS": (HIGHER, HIGHER), "MIN_PROGRAM_TEXEL_OFFSET": (LOWER,),
    "UNIFORM_BUFFER_OFFSET_ALIGNMENT": (LOWER,), "SUBPIXEL_BITS": (HIGHER,),
}
INVALID_ENUM, INVALID_VALUE, INVALID_OPERATION = 0x500, 0x501, 0x502
# Parameters the webgl probe reads through an extension, by the extension.
EXTENSION_PARAMETERS = {"MAX_TEXTURE_MAX_ANISOTROPY_EXT": "EXT_texture_filter_anisotropic"}


def webgl_order(name: str) -> tuple | None:
    if name in WEBGL_LIMITS:
        return WEBGL_LIMITS[name]
    return (HIGHER,) if name.startswith("MAX_") and name != "MAX_CLIENT_WAIT_TIMEOUT_WEBGL" else None


def claimed(order: str, model: float, real: float) -> float:
    return min(model, real) if order == HIGHER else max(model, real)


def expected_parameters(view: dict | None, stock: dict) -> dict:
    """The getParameter() values of one context version under the set `view`."""
    out = dict(stock)
    for name, real in stock.items():
        order, value = webgl_order(name), (view or {}).get("parameters", {}).get(name)
        if order is None or value is None:
            continue
        if isinstance(real, list) and isinstance(value, list) and len(value) == len(order) <= len(real):
            out[name] = [claimed(o, v, r) for o, v, r in zip(order, value, real)] + real[len(order):]
        elif not isinstance(real, list) and not isinstance(value, list):
            out[name] = claimed(order[0], value, real)
    return out


def expected_webgl(view: dict | None, stock: dict) -> dict:
    out = dict(stock, parameters=expected_parameters(view, stock["parameters"]))
    if view:
        out["extensions"] = [e for e in stock["extensions"] if e in view["extensions"]]
        # A parameter of an extension the set leaves out cannot be read (the probe reads it through the extension).
        out["parameters"] = {name: value for name, value in out["parameters"].items()
                             if EXTENSION_PARAMETERS.get(name) in (None, *out["extensions"])}
        precisions = dict(stock["precisions"])
        for key, value in view.get("shader_precision", {}).items():
            if key in precisions:
                precisions[key] = [min(v, r) for v, r in zip(value, precisions[key])]
        out["precisions"] = precisions
        most = out["parameters"].get("MAX_SAMPLES")
        out["samples"] = {name: [count for count in counts if most is None or count <= most]
                          for name, counts in stock["samples"].items()}
    return out


def expected_webgpu(view: dict | None, stock: dict | None) -> dict | None:
    if not view or not stock:
        return stock
    limits = {name: claimed(LOWER if name.startswith("min") else HIGHER, view["limits"][name], real)
              if name in view["limits"] else real for name, real in stock["limits"].items()}
    return {"info": {k: view.get(k, "") for k in ("vendor", "architecture", "device", "description")},
            "features": [f for f in stock["features"] if f in view["features"]], "limits": limits}


def check_gpu_values(checks, label: str, run_: dict, stock: dict, model: dict) -> None:
    gpu = model.get("gpu", {})
    for context in CONTEXTS:
        mine, base = results(run_, context), results(stock, context)
        if not mine or not base:
            continue
        for kind in ("webgl", "webgl2"):
            got, real = (mine.get("webgl") or {}).get(kind), (base.get("webgl") or {}).get(kind)
            if got is None or real is None:
                continue
            exp = expected_webgl(gpu.get(kind), real)
            checks.surface = "webgl"
            for part in ("parameters", "extensions", "precisions", "samples", "attributes"):
                checks.expect(f"{label}: {context} {kind} {part} from the GPU set", got.get(part) == exp.get(part),
                              [exp.get(part), got.get(part)])
        checks.surface = "webgpu"
        exp_gpu = expected_webgpu(gpu.get("webgpu"), base.get("webgpu"))
        checks.expect(f"{label}: {context} WebGPU adapter from the GPU set", mine.get("webgpu") == exp_gpu,
                      [exp_gpu, mine.get("webgpu")])


def check_gpu_behaviour(checks, label: str, run_: dict) -> None:
    """Each reported limit refuses one more and takes itself; nothing left out of the lists works."""
    tries = {"texture": INVALID_VALUE, "renderbuffer": INVALID_VALUE, "vertex_attrib": INVALID_VALUE,
             "texture_unit": INVALID_ENUM, "texture_3d": INVALID_VALUE, "samples": INVALID_OPERATION}
    checks.surface = "gpu_behaviour"
    for context in CONTEXTS:
        behaviour = results(run_, context).get("gpu_behaviour") or {}
        for kind in ("webgl_limits", "webgl2_limits"):
            limits = behaviour.get(kind)
            if limits is None:
                continue
            for name, error in tries.items():
                if name in limits:
                    checks.expect(f"{label}: {context} {kind} {name} enforced", limits[name] == [error, 0],
                                  limits[name])
            checks.expect(f"{label}: {context} {kind} extensions as listed",
                          limits["unlisted_available"] == [] and limits["listed_missing"] == [], limits)
            if "hidden_enum" in limits:
                checks.expect(f"{label}: {context} {kind} hidden extension's enum invalid",
                              limits["hidden_enum"] == [None, INVALID_ENUM], limits["hidden_enum"])
        gpu = behaviour.get("webgpu_limits")
        if gpu is not None:
            checks.expect(f"{label}: {context} WebGPU limits enforced",
                          gpu["above"] == "OperationError" and gpu["below_alignment"] == "OperationError", gpu)
            checks.expect(f"{label}: {context} WebGPU features as listed",
                          all(v == "TypeError" for v in gpu["hidden_features"].values()), gpu["hidden_features"])


def reduced_gpu(model: dict) -> dict:
    """`model` with a GPU set below the real one: lower limits, two extensions and a feature left out, so the
    checks see values clamped and enforced."""
    out = copy.deepcopy(model)
    gpu = out["gpu"]
    for kind in ("webgl", "webgl2"):
        parameters = gpu[kind]["parameters"]
        parameters.update(MAX_TEXTURE_SIZE=8192, MAX_RENDERBUFFER_SIZE=8192, MAX_CUBE_MAP_TEXTURE_SIZE=8192,
                          MAX_VIEWPORT_DIMS=[16384, 16384], MAX_VERTEX_ATTRIBS=12)
        if kind == "webgl2":
            parameters.update(MAX_3D_TEXTURE_SIZE=1024, MAX_SAMPLES=4, MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS=200704)
        gpu[kind]["extensions"] = [e for e in gpu[kind]["extensions"]
                                   if e not in ("EXT_texture_filter_anisotropic", "WEBGL_polygon_mode")]
    gpu["webgpu"]["limits"].update(maxBufferSize=1 << 30, maxTextureDimension2D=8192)
    gpu["webgpu"]["features"] = [f for f in gpu["webgpu"]["features"] if f != "shader-f16"]
    return out


def check_webgl_readback(checks, stock: dict, runs: dict[str, dict]) -> None:
    """readPixels() returns what the GPU drew (ADR 0010): Chrome's own pixels under every model and seed, antialiased
    edges included, and two reads of the same pixels agree."""
    checks.surface = "webgl"
    for context in CONTEXTS:
        base = results(stock, context).get("webgl_readback")
        if not base:
            continue
        checks.expect(f"webgl read-back {context}: the scene has antialiased edges", base["partial_pixels"] > 0, base)
        for label, run_ in runs.items():
            mine = results(run_, context).get("webgl_readback") or {}
            checks.expect(f"webgl read-back {label} {context}: Chrome's own pixels", mine.get("sha") == base["sha"],
                          [base, mine])
            checks.expect(f"webgl read-back {label} {context}: two reads agree", mine.get("repeat_equal") is True,
                          mine)
