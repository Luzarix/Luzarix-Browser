"""Facts read from page texts, in the shapes the sites show them."""

from __future__ import annotations

import facts
import pagetext


def blob(text: str) -> str:
    return pagetext.blob(pagetext.inner_text_lines(text))


def test_a_fact_is_the_first_group_of_the_first_match_or_none():
    fact = facts.Fact("x", r"value (\d+)")
    assert facts.fact_value(fact, "a value 12 and value 13") == "12"
    assert facts.fact_value(fact, "nothing here") is None


def test_many_joins_the_unique_matches_in_order_of_appearance():
    fact = facts.Fact("types", r"typ (\w+)", many=True)
    assert facts.fact_value(fact, "typ srflx x typ host y typ srflx") == "srflx, host"
    assert facts.fact_value(fact, "none") is None


def test_scope_limits_the_search_to_a_part_of_the_text():
    fact = facts.Fact("deductions", r"([A-Za-z][A-Za-z ]+? -\d+%)", scope=r"start (.*?) end")
    assert facts.fact_value(fact, "Other -9% start WebGL exception -5% end Later -1%") == "WebGL exception -5%"
    assert facts.fact_value(fact, "no markers -5%") is None


def test_creepjs_headless_scores():
    text = blob("Headless ce2546a9\nchromium: true\n19% like headless: 2eb544f2\n0% headless: 52defe05\n"
                "0% stealth: 0c019315\nplatform hints:\nArial\n\ncores: 6, ram: 32\n...screen: 1920 x 1080\n"
                "candidate:1 1 udp 1 2.27.14.186 53 typ srflx raddr 0.0.0.0\nTimezone536333da\n"
                "Eastern European Standard Time\nEurope, Kiev\n-27028692124000\n-120")
    found = facts.extract("creepjs", text)
    assert (found["like headless"], found["headless"], found["stealth"]) == ("19", "0", "0")
    assert found["WebRTC candidates"] == "srflx"
    assert found["cores / RAM"] == "6, ram: 32"
    assert found["screen"] == "1920 x 1080"
    assert found["timezone"] == "Eastern European Standard Time Europe, Kiev"


def test_pixelscan_verdict_lines():
    text = blob("Your Browser Fingerprint is inconsistent\nHow to Fix it?\nTimezone spoofed\nProxy detected\n"
                "No masking detected\nNo automated behavior detected\nFont hash\nc29ed6e33ca3a58de471b0c4daf45f65")
    found = facts.extract("pixelscan", text)
    assert found["verdict"] == "inconsistent"
    assert found["proxy"] == "Proxy detected"
    assert found["masking"] == "No masking detected"
    assert found["automation"] == "No automated behavior detected"
    assert found["font hash"] == "c29ed6e33ca3a58de471b0c4daf45f65"


def test_browserscan_authenticity_and_its_deductions():
    text = blob("Bot Detection: No Detection\nBrowser fingerprint authenticity: 90%\nUnexpand\nAd\nAd\n"
                "Different time zones\n-10%\n\nYour IP timezone does not match\n\nWhat websites see about you\n"
                "Canvas\n4D2FC0FF\nWebGL\n\n 9100EA34")
    found = facts.extract("browserscan", text)
    assert found["authenticity"] == "90%"
    assert found["deductions"] == "Different time zones -10%"
    assert found["bot"] == "No"
    assert (found["canvas"], found["WebGL"]) == ("4D2FC0FF", "9100EA34")


def test_fingerprint_json_values_tolerate_the_spaces_of_split_text_runs():
    split = '"suspect_score" : 10 , "tampering" : false , "vpn" : true , "bot" : "not_detected"'
    found = facts.extract("fingerprint", split)
    assert (found["suspect score"], found["tampering"], found["VPN"], found["bot"]) == ("10", "false", "true",
                                                                                         "not_detected")
    assert facts.extract("fingerprint", '"suspect_score": 15,')["suspect score"] == "15"


def test_browserleaks_pages_read_both_tab_separated_and_split_forms():
    canvas = facts.extract("browserleaks-canvas", blob("Signature\tC9135F659ED0DA6CF0536A566510131E\nUniqueness 100%"))
    assert canvas["signature"] == "C9135F659ED0DA6CF0536A566510131E"
    script = facts.extract("browserleaks-js", "webdriver false globalPrivacyControl true hardwareConcurrency 6")
    assert (script["webdriver"], script["globalPrivacyControl"], script["hardwareConcurrency"]) == ("false", "true", "6")
    fonts = facts.extract("browserleaks-fonts", "Report 155 fonts and 117 unique metrics found Unicode Glyphs")
    assert fonts["fonts and metrics"] == "155 fonts and 117 unique metrics found"


def test_the_font_hashes_of_browserleaks_are_read_with_and_without_a_colon():
    metrics, glyphs = "CE699BF2C75B7C53565C0FAF2398F2EE", "25B3CCD5"
    for mark in ("", ":"):
        page = f"Font Metrics{mark}\nFingerprint\n\u2714 {metrics}\nUnicode Glyphs{mark}\nFingerprint\n\u2714 {glyphs}"
        found = facts.extract("browserleaks-fonts", blob(page))
        assert (found["font metrics hash"], found["unicode glyphs hash"]) == (metrics, glyphs)


def test_a_renderer_string_with_nested_parentheses_is_read_whole():
    renderer = "ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) Direct3D11 vs_5_0 ps_5_0, D3D11)"
    found = facts.extract("creepjs", f"gpu: Google Inc. (NVIDIA) {renderer} userAgent: x")
    assert found["GPU"] == renderer


def test_a_very_long_value_is_cut():
    value = facts.fact_value(facts.Fact("x", r"(a+)"), "a" * 1000)
    assert len(value) == facts.MAX_VALUE and value.endswith("…")


def test_a_site_without_facts_gives_none():
    assert facts.extract("unknown-site", "anything") == {}
