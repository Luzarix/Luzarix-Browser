from surfaces_lies import check_timers
from surfaces_run import CONTEXTS
from surfaces_values import Checks

CHROME = {"now_step_ms": 0.1, "webgl_from_memory": ["MAX_TEXTURE_SIZE"]}


def failed(stock: dict, mine: dict) -> int:
    checks = Checks()
    check_timers(checks, "model", *({"reports": {c: {"results": {"timers": seen}} for c in CONTEXTS}}
                                    for seen in (stock, mine)))
    return len(checks.failed)


def test_the_same_timers_pass():
    assert failed(CHROME, dict(CHROME)) == 0


def test_an_answer_that_comes_too_soon_fails():
    assert failed(CHROME, {**CHROME, "webgl_from_memory": ["MAX_TEXTURE_SIZE", "UNMASKED_RENDERER"]}) == len(CONTEXTS)


def test_the_same_error_twice_is_no_pass():
    assert failed({"error": "TypeError"}, {"error": "TypeError"}) == len(CONTEXTS)
