"""The surface report: every row of docs/reference/surfaces.md is covered, verdicts and the page, and the engine model made of a
profile's documents."""

from __future__ import annotations

import json
import re
from pathlib import Path

import engine_checks
import gpu_family
import profile_keyboard
import profile_model
import report_rows
import surfaces_report
from surfaces_geolocation import check_geolocation, expected_position, with_position
from surfaces_profile import same_computer
from surfaces_values import Checks

ENGINE = Path(__file__).resolve().parents[2]
REPO = ENGINE.parent
SURFACES = ENGINE / "tests" / "surfaces"
MODEL = SURFACES / "models" / "windows10-gtx1650.json"
# Probes that are pages of their own, not folders with a probe.js in the bundle.
OWN_PAGES = {"geolocation": "geolocation/probe.html", "scaling": "harness/scaling.js"}


def test_every_row_of_the_register_is_covered():
    rows = report_rows.rows()
    assert [row.number for row in rows] == list(range(1, len(rows) + 1))
    assert {row.name for row in rows} == set(report_rows.COVERAGE)
    for name, coverage in report_rows.COVERAGE.items():
        assert coverage.probes or coverage.checks or coverage.unseen or coverage.elsewhere, name
        for probe in coverage.probes:
            assert (SURFACES / OWN_PAGES.get(probe, f"{probe}/probe.js")).is_file(), probe
            if probe not in OWN_PAGES:
                assert f".{probe} = " in (SURFACES / probe / "probe.js").read_text(encoding="utf-8"), probe
        for check in coverage.checks:
            assert check in engine_checks.CHECKS, check


def test_the_network_voices_are_the_services():
    source = (REPO / "service/crates/service/lb-service/src/runtime/model_sets.rs").read_text(encoding="utf-8")
    block = source[source.index("const CHROME_NETWORK_VOICES"):]
    block = block[:block.index("];")].replace("\\u{a0}", "\u00a0")
    assert re.findall(r'\("([^"]+)", "([^"]+)"\)', block) == profile_model.NETWORK_VOICES


def test_a_profile_becomes_the_engines_model():
    profile = json.loads((REPO / "docs/reference/examples/profile-windows11-desktop.json").read_text(encoding="utf-8"))
    # The example's GPU and font sets are illustrative: take ones the catalogue has.
    gpu = profile_model.catalogue()["gpu_sets"][0]
    profile["device"]["gpu"] = {"set": gpu["id"], "version": gpu["version"]}
    profile["device"]["fonts"] = {"set": "windows-11/en-US", "version": 1}
    model = profile_model.model_of({"profile": profile, "state": {"resolved": {
        "languages": ["de-DE", "de"], "timezone": "Europe/Berlin", "keyboard": "de-DE"}}})
    assert model["device"] == profile["device"]
    assert model["fonts"] and len(model["gpu"]) > 1
    assert len([v for v in model["voices"]["voices"] if not v["local_service"]]) == 19
    assert model["noise"] == profile["noise"]
    ready = json.loads(MODEL.read_text(encoding="utf-8"))
    assert profile_model.model_of(ready) is ready


def test_a_card_nobody_recorded_has_the_set_of_its_architecture():
    records = profile_model.catalogue()
    sets = gpu_family.with_sisters(records["gpu_sets"], records["gpu_cards"])
    assert len({s["id"] for s in sets}) == len(sets) > len(records["gpu_sets"])
    super_ = next(s for s in sets if s["id"] == "nvidia-geforce-gtx-1660-super-21c4-d3d11-win11")
    assert super_["unmasked_renderer"] == ("ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 SUPER (0x000021C4) Direct3D11 "
                                           "vs_5_0 ps_5_0, D3D11)")
    assert super_["webgl"] == records["gpu_sets"][0]["webgl"] and super_["source"]["origin"] == "derived"


def test_chrome_is_compared_on_the_models_screen_and_text_setting():
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    assert same_computer(model) == ("--force-device-scale-factor=1",)
    model["device"]["screens"][0]["dpr"] = 1.25
    model["device"]["text_rendering"] = {"smoothing": "cleartype", "tuned": {"contrast": 1.0, "gamma": 1.4}}
    assert same_computer(model) == ("--force-device-scale-factor=1.25", "--text-contrast=1.0", "--text-gamma=1.4")


def test_the_golden_models_of_the_service_are_built_the_same():
    """The files the Rust test `golden` of lb-service compares with the service's own building."""
    files = sorted((REPO / "service/tests/fixtures/engine_models").glob("*.json"))
    assert len(files) >= 3
    for path in files:
        golden = json.loads(path.read_text(encoding="utf-8"))
        built = profile_model.model_of({"profile": golden["profile"], "state": golden["state"]})
        assert built == golden["model"], path.name


def test_a_language_alone_picks_the_services_keyboard():
    found = {language: profile_keyboard.keyboard_of_language(language)
             for language in ("de-AT", "en-GB", "zh-CN", "ja", "es-419", "vi-VN", "xx")}
    assert found == {"de-AT": "de-AT", "en-GB": "en-GB", "zh-CN": "en-US", "ja": "ja-JP", "es-419": "es-MX",
                     "vi-VN": "en-US", "xx": "en-US"}


def test_the_position_is_the_models_or_unavailable():
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    assert expected_position(model) == {"error": 2}
    placed = with_position(model)
    checks = Checks()
    check_geolocation(checks, placed, {"position": expected_position(placed)})
    check_geolocation(checks, model, {"position": {"latitude": 1.0}})
    assert [item["ok"] for item in checks.items] == [True, False]


def test_a_failed_check_fails_its_row_and_shows_in_the_page():
    model = json.loads(MODEL.read_text(encoding="utf-8"))
    exp = {key: "x" for key in ("user_agent", "platform", "brands", "platform_version", "architecture", "bitness",
                                "full_version", "webgl_vendor", "webgl_renderer", "battery")}
    exp["hardware_concurrency"] = 4
    run_ = {"reports": {"main": {"results": {"math": {"sin": "<b>"}}}}}
    checks = [{"check": "native main: Math bits unchanged", "surface": "math", "ok": False, "detail": ["a", "<b>"]},
              {"check": "plugins", "surface": "plugins", "ok": True}]
    report = surfaces_report.build(model, exp, run_, checks, {}, {"profile": "test"})
    verdicts = {row["name"]: row["verdict"] for row in report["rows"]}
    assert verdicts["math"] == "fail" and verdicts["plugins"] == "pass"
    assert verdicts["tls"] == "not visible to a page" and verdicts["clipboard"] == "checked elsewhere"
    assert verdicts["canvas"] == "not checked"
    assert surfaces_report.failed_rows(report) == ["math"]
    page = surfaces_report.render(report)
    assert "Differs: native main: Math bits unchanged" in page and "<b>" not in page
    assert 'Failed: <a href="#row-math">math</a>' in page
