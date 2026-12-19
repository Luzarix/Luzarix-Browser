"""Expectations of the audio surface (row 11) for surfaces_check.py: an AudioContext runs at the model's sample rate,
its interactive baseLatency follows the model's OS buffer, destination.maxChannelCount is the model's within the
real output's; offline renders and analyser data carry the seed's noise (the same in every run of a seed, another
for another seed, never Chrome's own), and silence stays exact."""

from __future__ import annotations

import copy

from surfaces_run import results

WINDOWS = ["main", "iframe-same", "iframe-cross"]  # Web Audio exists in windows only


def audio_of(model: dict) -> dict:
    audio = model["device"].get("audio") or {}
    return {"sample_rate": audio.get("sample_rate", 48000), "max_channel_count": audio.get("max_channel_count", 2)}


def base_latency(model: dict, rate: float) -> float:
    """The interactive baseLatency: the OS buffer (256 frames on macOS, 10 ms on Windows) or the render quantum."""
    frames = 256 if model["device"]["os"]["name"] == "macos" else round(rate / 100)
    return max(frames, 128) / rate


def other_audio(model: dict) -> dict:
    """`model` with another output: 44.1 kHz, mono."""
    out = copy.deepcopy(model)
    out["device"]["audio"] = {"sample_rate": 44100, "max_channel_count": 1}
    return out


def check_output(checks, label: str, run_: dict, stock: dict, model: dict) -> None:
    claimed = audio_of(model)
    for context in WINDOWS:
        base, got = results(stock, context).get("audio"), results(run_, context).get("audio")
        if not base:
            continue
        out = (got or {}).get("output", {})
        rate = claimed["sample_rate"]
        checks.expect(f"{label}: {context} audio sample rate", out.get("sample_rate") == rate and
                      out.get("playback_sample_rate") == rate, out)
        checks.expect(f"{label}: {context} audio base latency",
                      abs(out.get("base_latency", -1) - base_latency(model, rate)) < 1e-9, out)
        channels = min(claimed["max_channel_count"], base["output"]["max_channel_count"])
        checks.expect(f"{label}: {context} audio channels", out.get("max_channel_count") == channels, out)
        checks.expect(f"{label}: {context} silence stays exact", (got or {}).get("silent") is True, got)


def check_audio(checks, stock: dict, first: dict, again: dict, other: dict, models: tuple[dict, dict]) -> None:
    check_output(checks, "model A", first, stock, models[0])
    check_output(checks, "model B", other, stock, models[1])
    for context in WINDOWS:
        base = (results(stock, context).get("audio") or {}).get("rendered")
        if not base:
            continue
        a, a2, b = ((results(r, context).get("audio") or {}) for r in (first, again, other))
        mine = a.get("rendered", {})
        checks.expect(f"audio noise {context}: two renders agree", mine.get("sha") == a.get("again"), a)
        checks.expect(f"audio noise {context}: same in every run of a seed",
                      mine == a2.get("rendered"), [mine, a2.get("rendered")])
        for part in ("sha", "frequencies", "time"):
            checks.expect(f"audio noise {context}: {part} moved from Chrome's", mine.get(part) != base[part],
                          [base, mine])
        checks.expect(f"audio noise {context}: differs between seeds",
                      mine.get("sha") != (b.get("rendered") or {}).get("sha"), [mine, b.get("rendered")])
        checks.expect(f"audio noise {context}: the sum moves by a trace", abs(mine.get("sum", 0) - base["sum"]) < 0.01,
                      [base["sum"], mine.get("sum")])
