"""Row 16 (WU-B2-13): canPlayType, MediaSource.isTypeSupported, MediaCapabilities and the RTP codecs of WebRTC are
Chrome's own on the model's OS — the model's OS is the host's, so every context answers as without a model (smooth
and power-efficient decoding follow the real GPU, as the claimed GPU is of the host's family)."""

from __future__ import annotations

from surfaces_run import CONTEXTS, results


def check_media_capabilities(checks, stock: dict, model_run: dict) -> None:
    checks.surface = "media_capabilities"
    for context in CONTEXTS:
        base = results(stock, context).get("media_capabilities")
        mine = results(model_run, context).get("media_capabilities")
        checks.expect(f"model A: {context} media capabilities as Chrome's", mine is not None and mine == base,
                      [base, mine])
