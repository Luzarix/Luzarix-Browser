"""Pure parts of the check of downloads, permissions and the network log (WU-B4-06, WU-B5-05)."""

from __future__ import annotations

import copy

import context_check


def request(kind: str, status: int = 200) -> dict:
    return {"method": "GET", "resource_type": kind, "status": status}


def ended(name: str, state: str = "completed") -> dict:
    size = len(context_check.FILE)
    return {"started": {}, "finished": {"download": {"state": state, "received_bytes": size, "page": "p1",
                                                     "path": f"C:/saved/{name}"}}}


SEEN = {
    "log": {"document": request("document"), "script": request("script"), "image": request("image", 404),
            "xhr": request("xhr"), "refused": {"method": "GET", "resource_type": "xhr", "error": "ERR_UNSAFE_PORT"},
            "after": None},
    "downloads": {"file": ended("file.bin"), "tool": ended("tool.exe"), "slow": ended("slow.bin", "cancelled"),
                  "progress": {"total_bytes": context_check.SLOW_SIZE}, "cancelled twice": "not_found",
                  "relative folder": "invalid_params", "files": {"file.bin": True, "tool.exe": True},
                  "list": [{"path": f"C:/saved/{name}"} for name in ("slow.bin", "tool.exe", "file.bin")]},
    "permissions": {"at first": "prompt", "granted": "granted", "denied": "denied", "prompt": "prompt",
                    "changes": ["granted", "denied", "prompt"], "notifications": "denied", "camera": "granted",
                    "no site": "invalid_params"},
}


def test_what_the_engine_should_tell_passes():
    assert context_check.failures(SEEN) == []


def test_each_wrong_answer_is_named():
    seen = copy.deepcopy(SEEN)
    seen["log"]["refused"] = None
    seen["log"]["after"] = request("xhr")
    seen["downloads"]["tool"]["finished"] = None
    seen["downloads"]["files"] = {"file.bin": True}
    seen["permissions"]["changes"] = []
    assert context_check.failures(seen) == [
        "a failed request is logged", "the log is off", "a program is saved", "both files are whole",
        "the page hears of changes"]
