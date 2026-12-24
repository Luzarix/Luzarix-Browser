"""Pure parts of the check of a profile's language (WU-B2-23)."""

from __future__ import annotations

import copy

import locale_check as check

SEEN = {locale: check.expected(locale) for locale in check.CHROME}


def test_chrome_s_own_values_pass():
    assert SEEN["de"]["page"]["language"] == "de-DE" and SEEN["de"]["page"]["intl"] == "de"
    assert check.failures(SEEN) == []


def test_each_part_that_differs_is_named():
    seen = copy.deepcopy(SEEN)
    seen["de"]["worker"]["intl"] = "de-DE"
    seen["ja"]["words"] = "Please fill out this field."
    del seen["ru"]
    assert check.failures(seen) == ["de: worker", "ja: words", "ru: page", "ru: worker", "ru: words"]
