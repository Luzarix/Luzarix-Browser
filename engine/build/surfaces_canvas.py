"""Canvas part of the surface check (WU-A-06, row 10): per context and canvas kind the hash, the pixels and how reads
agree, compared across runs (restart, another seed, without a model, surfaces left native). Nothing changes pixels
after rendering (ADR 0010): every read-back path gives what was drawn, the seed changes no pixel, and exact scenes stay
exact.
"""

from __future__ import annotations

import base64

from surfaces_expect import decode_png

# How many times more pixels may differ where Chrome drew the letters with other settings.
OTHER_TEXT = 3
CONTEXTS = ["main", "iframe-same", "iframe-cross", "dedicated", "shared", "service"]


def results(run_: dict, context: str) -> dict:
    return run_["reports"].get(context, {}).get("results", {})


def canvas_view(run_: dict) -> dict:
    """Per context and canvas kind: sha, self-consistency, PNG == getImageData, pixels."""
    view = {}
    for context in CONTEXTS:
        canvas = results(run_, context).get("canvas") or {}
        for kind in ("offscreen", "element"):
            part = canvas.get(kind)
            if not part:
                continue
            pixels = base64.b64decode(part["pixels"])
            png = decode_png(base64.b64decode(part["png"]))[2]
            view[(context, kind)] = {"sha": part["sha"], "pixels": pixels, "png_equals_pixels": png == pixels,
                                     "repeat_differs": set(part["repeat_differs"]),
                                     "region_differs": set(part["region_differs"]),
                                     "painted": part.get("painted"),
                                     "encodings_agree": part.get("png_repeat_equal", True) and
                                     part.get("blob_equals_data_url", True)}
    return view


def moved_pixels(a: bytes, b: bytes) -> int:
    return sum(1 for i in range(0, min(len(a), len(b)), 4) if a[i:i + 4] != b[i:i + 4])


def check_canvas(checks, stock: dict, first: dict, again: dict, other_seed: dict | None = None,
                 disabled: dict | None = None, same_text: bool = True) -> dict:
    """`other_seed` and `disabled`: runs of another seed and with the surface left native, when there are. `same_text`:
    Chrome drew its text with the model's settings; otherwise other pixels at the edges of letters differ, about as
    many (noise would change thousands)."""
    views = {name: canvas_view(r) for name, r in
             [("stock", stock), ("a", first), ("a_again", again), ("b", other_seed or {"reports": {}}),
              ("disabled", disabled or {"reports": {}})]}
    moved = {}
    checks.surface = "canvas"
    for key, a in views["a"].items():
        name = f"{key[0]} {key[1]}"
        base = views["stock"].get(key)
        checks.expect(f"canvas {name}: encodings repeat exactly", a["encodings_agree"])
        checks.expect(f"canvas {name}: decoded PNG equals getImageData",
                      a["png_equals_pixels"] or (base and not base["png_equals_pixels"]))
        if base:
            for reads in ("repeat_differs", "region_differs"):
                like_chrome = a[reads] <= base[reads] if same_text else len(a[reads]) <= OTHER_TEXT * len(base[reads])
                where = "only where Chrome itself differs" if same_text else "about as much as in Chrome itself"
                checks.expect(f"canvas {name}: {reads} {where}", like_chrome,
                              [len(base[reads]), len(a[reads]), sorted(a[reads] - base[reads])[:10]])
        checks.expect(f"canvas {name}: pixels painted one by one read back exactly", a["painted"] == 0,
                      a["painted"])
        checks.expect(f"canvas {name}: same after a restart", a["sha"] == views["a_again"].get(key, {}).get("sha"))
        if other_seed:
            checks.expect(f"canvas {name}: another seed, the same pixels", a["sha"] == views["b"].get(key, {}).get("sha"))
        if base:
            # Only what the model's fonts and text settings draw otherwise than the host (none for model A).
            moved[name] = moved_pixels(base["pixels"], a["pixels"])
        if base and disabled:
            checks.expect(f"canvas {name}: native when disabled",
                          views["disabled"].get(key, {}).get("sha") == base["sha"])
    for one in CONTEXTS:
        for two in CONTEXTS:
            k1, k2 = (one, "offscreen"), (two, "offscreen")
            if one < two and k1 in views["stock"] and k2 in views["stock"] and k1 in views["a"] and k2 in views["a"]:
                same = views["stock"][k1]["sha"] == views["stock"][k2]["sha"]
                checks.expect(f"canvas {one} = {two} as without a model",
                              (views["a"][k1]["sha"] == views["a"][k2]["sha"]) == same)
    return moved
