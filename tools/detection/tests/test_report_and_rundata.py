"""Run folders and the Markdown report built from two of them."""

from __future__ import annotations

import json

import profile_info
import report
import rundata


def make_run(folder, kind, browser, pages: dict[str, list[str]], failed: dict[str, str] | None = None, **meta):
    run = rundata.RunFolder(folder, kind, browser=browser, **meta)
    for name, lines in pages.items():
        run.site_ok(name, lines, 1.5)
    for name, error in (failed or {}).items():
        run.site_failed(name, error)
    return run


def test_a_run_folder_keeps_pages_and_statuses_after_every_site(tmp_path):
    run = make_run(tmp_path / "engine", "engine", "159.0.8154.58", {"creepjs": ["a", "b"]}, {"pixelscan": "timeout"})
    data = json.loads((tmp_path / "engine" / "run.json").read_text(encoding="utf-8"))
    assert data["schema"] == rundata.SCHEMA and data["browser"] == "159.0.8154.58"
    assert data["sites"]["creepjs"]["lines"] == 2 and data["sites"]["pixelscan"]["status"].startswith("failed")
    assert (tmp_path / "engine" / "creepjs.txt").read_text(encoding="utf-8") == "a\nb"
    assert rundata.site_status(run.data, tmp_path / "engine", "creepjs") == "ok"
    assert rundata.site_status(run.data, tmp_path / "engine", "pixelscan") == "failed: timeout"
    assert rundata.site_status(run.data, tmp_path / "engine", "fingerprint") == "missing"


def test_an_empty_page_text_is_a_failure_and_a_folder_without_run_json_is_read_by_its_files(tmp_path):
    run = make_run(tmp_path / "empty", "engine", "1", {"creepjs": []})
    assert rundata.site_status(run.data, tmp_path / "empty", "creepjs") == "failed: empty page text"
    plain = tmp_path / "plain"
    plain.mkdir()
    (plain / "creepjs.txt").write_text("text", encoding="utf-8")
    loaded = rundata.load_run(plain)
    assert rundata.site_status(loaded, plain, "creepjs") == "ok"


def test_the_report_has_a_pasteable_table_and_the_differences(tmp_path):
    make_run(tmp_path / "engine", "engine", "159.0.8154.58",
             {"browserleaks-fonts": ["Report 111 fonts and 77 unique metrics found"],
              "browserleaks-canvas": ["Signature C9135F659ED0DA6CF0536A566510131E"]},
             {"creepjs": "timeout"}, profile="Windows 11, 6 cores")
    make_run(tmp_path / "control", "control", "159.0.8154.58",
             {"browserleaks-fonts": ["Report 155 fonts and 117 unique metrics found"],
              "browserleaks-canvas": ["Signature C9135F659ED0DA6CF0536A566510131E"],
              "creepjs": ["19% like headless"]})
    text = report.build(tmp_path / "engine", tmp_path / "control", title="Package 1")
    assert text.startswith("# Package 1\n")
    assert "Profile: Windows 11, 6 cores." in text
    assert "| Site | Engine | Chrome for Testing 159.0.8154.58 | Verdict |" in text
    assert "| browserleaks-canvas | signature C9135F659ED0DA6CF0536A566510131E | the same | same |" in text
    assert "| browserleaks-fonts | fonts and metrics 111 fonts and 77 unique metrics found | " \
           "fonts and metrics 155 fonts and 117 unique metrics found (the other facts the same) | differs |" in text
    assert "| creepjs | failed: timeout | ok | not compared |" in text
    assert "### browserleaks-fonts" in text and "| fonts and metrics | 111 fonts" in text
    assert "Engine: failed: timeout. Chrome for Testing 159.0.8154.58: ok." in text
    assert text.endswith("\n") and "\r" not in text


def test_a_cell_never_breaks_the_table():
    assert report.cell("a|b\nc") == "a\\|b c"


def test_profile_summary_names_what_the_profile_claims():
    info = {"profile": {"device": {"os": {"name": "windows", "version": "11"}, "cpu": {"cores": 6}, "memory_gb": 16,
                                   "gpu": {"set": "nvidia-gtx-1660"}, "fonts": {"set": "windows-11/en-US"},
                                   "screens": [{"width": 1920, "height": 1080}]}}}
    assert profile_info.profile_summary(info) == (
        "Windows 11, GPU set nvidia-gtx-1660, 6 cores, 16 GB, 1920x1080, fonts windows-11/en-US")
    assert profile_info.profile_summary({"profile": {}}) == ""


def test_profile_id_reads_both_answer_shapes():
    assert profile_info.profile_id({"id": "a"}) == "a"
    assert profile_info.profile_id({"profile": {"id": "b"}}) == "b"
