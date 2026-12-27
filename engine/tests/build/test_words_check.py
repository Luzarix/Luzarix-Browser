"""`words_check.py`: what it accepts, and how it finds a masked address in a program."""

import words_check as check

NAMES = ["words.test", check.MASKED_NAME, "www.youtube.com", check.MASKED_NAME]


def answers() -> dict:
    return {check.SITE: {"play": check.NO_GESTURE, "pay": check.NO_BILLING, "kept": False,
                         "hyphens": {"en": True, "de": True, "ru": True}},
            check.LISTED: {"play": "done", "interrupted": check.INTERRUPTED, "kept": True,
                           "reports": ["another", check.VIBRATE]}}


def test_the_answers_of_chrome_pass():
    assert all(check.judged(answers(), True, [], NAMES).values())


def test_every_other_answer_is_named():
    failed = [name for name, passed in check.judged({}, False, ["See goo.gl.qjz9zk/1"], []).items() if not passed]
    assert len(failed) == len(check.judged({}, False, [], [])) and "words are hyphenated" in failed


def test_a_masked_name_is_asked_for_by_the_page_only():
    def rule(names):
        return [passed for name, passed in check.judged(answers(), True, [], names).items() if "masked name" in name]
    assert rule(NAMES) == [True] and rule(["words.test"]) == [False]
    assert rule([*NAMES, "update.9oo91eapis.qjz9zk"]) == [False]


def test_a_genuine_chrome_is_not_asked_for_dictionaries():
    chrome = answers()
    chrome[check.SITE]["hyphens"] = {"en": False, "de": False, "ru": False}
    assert all(check.judged(chrome, True, [], [], reference=True).values())


def test_masked_sentences_are_found_in_a_program():
    program = (b"\x01\x02play() failed. https://goo.gl.qjz9zk/xX8pDD\0\0https://update.9oo91eapis.qjz9zk/service\0"
               b"See https://www.ch40mestatus.qjz9zk/feature/1 for more.\n\0font-src https://fonts.95tat1c.qjz9zk;\0"
               b"https://ch40mestatus.qjz9zk/feature/2 and https://x/#SandboxExternalProtocolBlocked\0"
               b"play() failed. https://goo.gl.qjz9zk/xX8pDD")
    assert check.masked_sentences(program) == ["\x01\x02play() failed. https://goo.gl.qjz9zk/xX8pDD",
                                               "See https://www.ch40mestatus.qjz9zk/feature/1 for more.",
                                               "play() failed. https://goo.gl.qjz9zk/xX8pDD"]
    assert check.masked_sentences(b"no masks here") == []
