"""Row 11 expectations: the model's audio output, and offline renders that stay Chrome's own."""

from __future__ import annotations

import surfaces_audio as audio

WINDOWS = {"device": {"os": {"name": "windows"}, "audio": {"sample_rate": 48000, "max_channel_count": 2}}}


class Checks:
    def __init__(self):
        self.items = []

    def expect(self, name, ok, detail=None):
        self.items.append((name, bool(ok)))


def report(output, rendered, again=None, silent=True):
    return {"reports": {"main": {"results": {"audio": {
        "output": output, "rendered": rendered, "again": again or rendered["sha"], "silent": silent}}}}}


def test_base_latency_follows_the_os_buffer():
    assert audio.base_latency(WINDOWS, 48000) == 0.01
    assert audio.base_latency({"device": {"os": {"name": "macos"}}}, 48000) == 256 / 48000


def test_other_audio_is_another_output():
    assert audio.audio_of(audio.other_audio(WINDOWS)) == {"sample_rate": 44100, "max_channel_count": 1}
    assert audio.audio_of({"device": {}}) == {"sample_rate": 48000, "max_channel_count": 2}


def test_checks_pass_for_the_models_output_and_chromes_own_render():
    host = {"sample_rate": 44100, "playback_sample_rate": 44100, "base_latency": 0.01, "max_channel_count": 2}
    rendered = {"sum": 12.5, "sha": "s", "frequencies": "sf", "time": "st"}
    stock = report(host, rendered)
    mine = {"sample_rate": 48000, "playback_sample_rate": 48000, "base_latency": 0.01, "max_channel_count": 2}
    other_output = {"sample_rate": 44100, "playback_sample_rate": 44100, "base_latency": 0.01, "max_channel_count": 1}
    runs = {"model A": (report(mine, rendered), WINDOWS),
            "model B": (report(other_output, rendered), audio.other_audio(WINDOWS))}
    checks = Checks()
    audio.check_audio(checks, stock, runs)
    assert checks.items and all(ok for _, ok in checks.items)


def test_a_changed_render_or_output_fails():
    host = {"sample_rate": 44100, "playback_sample_rate": 44100, "base_latency": 0.01, "max_channel_count": 2}
    stock = report(host, {"sum": 12.5, "sha": "s", "frequencies": "sf", "time": "st"})
    noised = report(host, {"sum": 12.5001, "sha": "a", "frequencies": "af", "time": "at"})
    checks = Checks()
    audio.check_audio(checks, stock, {"model A": (noised, WINDOWS)})
    failed = {name for name, ok in checks.items if not ok}
    assert failed == {"model A: main audio sample rate", "model A: main audio render is Chrome's own"}
