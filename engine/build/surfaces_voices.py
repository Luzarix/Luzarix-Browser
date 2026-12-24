"""Row 14 (WU-B2-12): speechSynthesis.getVoices() in every window is the model's voice set as Chrome sends a list
(voiceURI = name, the default voice first), and speak() with a model voice the host lacks does what it does with a
host voice; disabled, the voices are the host's."""

from __future__ import annotations

from surfaces_run import results

WINDOWS = ["main", "iframe-same", "iframe-cross"]


def expected_voices(model: dict) -> list[dict]:
    """The model's voices as a page reads them: its default voice first, the rest in the set's order."""
    voices = list(model["voices"]["voices"])
    first = next((i for i, voice in enumerate(voices) if voice.get("default")), None)
    if first is not None:
        voices.insert(0, voices.pop(first))
    return [{"name": v["name"], "lang": v["lang"], "local": v.get("local_service", True), "default": i == 0,
             "uri": v["name"]} for i, v in enumerate(voices)]


def check_voices(checks, stock: dict, model_run: dict, disabled: dict | None, model: dict) -> None:
    checks.surface = "voices"
    expected = expected_voices(model)
    for context in WINDOWS:
        base = results(stock, context).get("voices") or {}
        mine = results(model_run, context).get("voices") or {}
        off = results(disabled or {"reports": {}}, context).get("voices") or {}
        checks.expect(f"model A: {context} voices are the model's", mine.get("voices") == expected,
                      [expected, mine.get("voices")])
        if disabled:
            checks.expect(f"disabled {context}: voices native", off.get("voices") == base.get("voices"),
                          [base.get("voices"), off.get("voices")])
    main = results(model_run, "main").get("voices") or {}
    checks.expect("model A: speak() with a voice the host lacks does what a host voice does",
                  main.get("speak_last") is not None and main.get("speak_last") == main.get("speak_first"), main)
