"""Row 14 expectations: the model's voices as a page reads them."""

from __future__ import annotations

import surfaces_voices as voices


def test_the_default_voice_comes_first_and_voice_uri_is_the_name():
    model = {"voices": {"voices": [{"name": "Zira", "lang": "en-US"},
                                   {"name": "David", "lang": "en-US", "default": True},
                                   {"name": "Google", "lang": "en-US", "local_service": False}]}}
    assert voices.expected_voices(model) == [
        {"name": "David", "lang": "en-US", "local": True, "default": True, "uri": "David"},
        {"name": "Zira", "lang": "en-US", "local": True, "default": False, "uri": "Zira"},
        {"name": "Google", "lang": "en-US", "local": False, "default": False, "uri": "Google"}]
