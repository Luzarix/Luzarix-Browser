"""One job of the CI chain: the time it may use, the outputs it writes, and what it does when ninja finishes, runs
out of time or fails."""

from __future__ import annotations

import time

import pytest

import ci_report
import common
import ci_stage


def test_ninja_gets_what_is_left_of_the_job_after_the_reserve():
    assert ci_stage.minutes_left(time.time()) == ci_stage.JOB_LIMIT_MINUTES - ci_stage.PACK_RESERVE_MINUTES
    assert ci_stage.minutes_left(time.time() - 60 * 60) == 250
    assert ci_stage.minutes_left(time.time() - 24 * 60 * 60) == 0


class Calls:
    """A chain job with its scripts replaced: records what ran, answers `build.py` with `build_code`."""

    def __init__(self, monkeypatch, tmp_path, build_code=0, prepared=0):
        self.ran, self.packed = [], []
        monkeypatch.setattr(ci_stage, "free_gib", lambda _path: 500)
        monkeypatch.setattr(ci_stage, "prepare", lambda *_args: prepared)
        monkeypatch.setattr(ci_stage, "publish_summary", lambda *_args: self.ran.append("summary"))
        monkeypatch.setattr(ci_stage.ci_state, "pack", lambda _root, out: self.packed.append(out))
        monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: self.ran.append(script) or build_code)
        self.output = tmp_path / "output.txt"
        monkeypatch.setenv("GITHUB_OUTPUT", str(self.output))

    def text(self):
        return self.output.read_text(encoding="utf-8") if self.output.exists() else ""


def run(tmp_path, *extra):
    return ci_stage.main(["--root", str(tmp_path / "lb"), "--state-out", str(tmp_path / "state"), *extra])


def test_a_finished_build_says_so_and_packs_nothing(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path)
    assert run(tmp_path) == 0
    assert calls.text() == "finished=true\n" and calls.packed == [] and calls.ran == ["build.py"]


def test_a_job_out_of_time_packs_the_state_and_the_chain_goes_on(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, build_code=ci_stage.TIMEOUT_EXIT)
    assert run(tmp_path) == 0
    assert calls.text() == "finished=false\n" and calls.packed == [tmp_path / "state"]


def test_a_failed_build_fails_the_job_with_a_summary(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, build_code=1)
    assert run(tmp_path) == 1
    assert calls.text() == "" and calls.packed == [] and calls.ran[-1] == "summary"


def test_a_failed_preparation_stops_before_ninja(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path, prepared=2)
    assert run(tmp_path) == 2
    assert "build.py" not in calls.ran


def test_a_job_with_almost_no_time_left_packs_without_building(monkeypatch, tmp_path):
    calls = Calls(monkeypatch, tmp_path)
    assert run(tmp_path, "--job-started", str(time.time() - 6 * 3600)) == 0
    assert calls.ran == [] and calls.text() == "finished=false\n" and calls.packed


def test_a_disk_too_small_for_chromium_is_refused(monkeypatch, tmp_path):
    Calls(monkeypatch, tmp_path)
    monkeypatch.setattr(ci_stage, "free_gib", lambda _path: 20)
    with pytest.raises(SystemExit, match="does not fit"):
        run(tmp_path)


NINJA_LOG = """[100/58953] CXX obj/base/base/a.obj
[101/58953] CXX obj/luzarix/browser/control/control/control_server.obj
FAILED: obj/luzarix/browser/control/control/control_server.obj
clang-cl.exe /c ../../luzarix/browser/control/control_server.cc /Foobj/x.obj
../../luzarix/browser/control/control_server.cc(47,39): error: no member named 'GetResidentSetSize'
note: declared here
1 error generated.
[102/58953] CXX obj/base/base/b.obj
FAILED: obj/second.obj
../../second.cc(1,1): fatal error: 'missing.h' file not found
ninja: build stopped: subcommand failed.
"""


def test_failed_steps_are_listed_with_their_error_lines():
    failed = ci_report.failures_in(NINJA_LOG)
    assert len(failed) == 2
    assert failed[0].startswith("FAILED: obj/luzarix/browser/control/control/control_server.obj")
    assert "no member named 'GetResidentSetSize'" in failed[0] and "note: declared here" not in failed[0]
    assert "missing.h" in failed[1]
    assert ci_report.progress_in(NINJA_LOG) == (102, 58953)


def test_the_summary_names_progress_and_failures(tmp_path):
    log = tmp_path / "build.log"
    log.write_text(NINJA_LOG, encoding="utf-8")
    text = ci_report.summary(log, "The build failed")
    assert "### The build failed" in text and "Progress: 102 of 58953 steps" in text and "2 failed step(s)" in text


def test_the_volumes_of_an_earlier_state_are_deleted_once_unpacked(monkeypatch, tmp_path):
    volumes = tmp_path / "state"
    volumes.mkdir()
    (volumes / "state.zip.001").write_bytes(b"x")
    unpacked, ran = [], []
    monkeypatch.setattr(ci_stage.ci_state, "unpack", lambda root, source: unpacked.append(source.exists()))
    monkeypatch.setattr(ci_stage, "run_script", lambda script, *args: ran.append(script) or 0)
    assert ci_stage.prepare(str(tmp_path / "lb"), "official", volumes) == 0
    assert unpacked == [True] and not volumes.exists()
    assert ran == ["fetch.py", "apply.py", "configure.py"]


def test_the_failed_logs_are_printed_into_the_job_log_and_the_summary(monkeypatch, tmp_path, capsys):
    state = tmp_path / "lb" / common.Pins.read().chromium / "state"
    state.mkdir(parents=True)
    (state / "build-official-1.log").write_text("[3/9] CXX a.obj\nFAILED: obj/a.obj\nx.cc(4): error C2065: 'q'\n",
                                                encoding="utf-8")
    (state / "build-official-2.log").write_text("[9/9] LINK chrome.exe\n", encoding="utf-8")
    summary_file = tmp_path / "summary.md"
    monkeypatch.setenv("GITHUB_STEP_SUMMARY", str(summary_file))
    ci_stage.publish_summary(str(tmp_path / "lb"), "Our own files do not compile")
    printed = capsys.readouterr().out
    assert "FAILED: obj/a.obj" in printed and "error C2065" in printed and "build-official-2.log" not in printed
    assert "error C2065" in summary_file.read_text(encoding="utf-8")


def test_without_a_failed_step_the_newest_log_is_shown(monkeypatch, tmp_path, capsys):
    state = tmp_path / "lb" / common.Pins.read().chromium / "state"
    state.mkdir(parents=True)
    (state / "build-official-1.log").write_text("[1/9] CXX a.obj\n", encoding="utf-8")
    (state / "build-official-2.log").write_text("[5/9] CXX b.obj\n", encoding="utf-8")
    monkeypatch.delenv("GITHUB_STEP_SUMMARY", raising=False)
    ci_stage.publish_summary(str(tmp_path / "lb"), "The build failed")
    assert "build-official-2.log" in capsys.readouterr().out
