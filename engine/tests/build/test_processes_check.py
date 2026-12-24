"""`processes_check.py`: what it accepts and what it names."""

import processes_check as check


def process(pid: int, kind: str, cpu: float = 0.0, **more) -> dict:
    return {"pid": pid, "kind": kind, "memory_bytes": 40 << 20, "cpu_percent": cpu, **more}


def seen() -> dict:
    own = {"profile": check.PROFILE}
    processes = [process(1, "browser"), process(2, "gpu"), process(3, "network"), process(4, "renderer", 60.0, **own),
                 process(5, "renderer", **own)]
    return {"processes": processes,
            "crashed": {"answer": "navigation_failed", "seconds": 0.4, "page": "p2",
                        "told": {"pid": 5, "kind": "renderer", "exit_code": -1, "pages": ["p2"], **own}},
            "network": {"pid": 3, "told": {"pid": 3, "kind": "network", "exit_code": 1}},
            "after": {"still": "ok", "busy": "ok"}, "later": [process(1, "browser"), process(7, "network")]}


def failed(run: dict) -> list[str]:
    return [name for name, passed in check.judged(run).items() if not passed]


def test_a_measured_and_told_run_passes():
    assert failed(seen()) == []


def test_processes_without_numbers_are_a_failure():
    run = seen()
    run["processes"] = [{**p, "cpu_percent": 0.0} for p in run["processes"]]
    assert failed(run) == ["the busy page is seen"]


def test_a_call_that_ran_into_its_limit_is_a_failure():
    run = seen()
    run["crashed"] = {**run["crashed"], "answer": "timeout", "seconds": 30.0}
    assert failed(run) == ["a page that crashes fails its call at once"]
