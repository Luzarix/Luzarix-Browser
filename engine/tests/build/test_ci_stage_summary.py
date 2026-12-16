"""What a failed build says: the failed steps of ninja's log with their error lines, printed into the job's log and
added to the job summary."""

from __future__ import annotations

import ci_report
import ci_stage
import common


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
