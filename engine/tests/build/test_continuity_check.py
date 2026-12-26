"""`continuity_check.py`: the rules about the digests and the compaction."""

import contextlib
import sqlite3
from types import SimpleNamespace

import continuity_check as check
from continuity_pages import FRAME


def fact(kind: str) -> dict:
    return {"kind": kind, "id": kind[0] * 64, "expires_minute": 1}


def judged(monkeypatch, before: dict, after: dict, compacted=(3_000_000, 10_000), plain=(), outside=(),
           bound=("b1", "b2")) -> dict[str, bool]:
    monkeypatch.setattr(check, "stored", lambda folder, database, question: [b"l10 sealed"])
    monkeypatch.setattr(check, "preferences_reset", lambda folder: False)
    monkeypatch.setattr(check, "model_seen", lambda report: True)
    monkeypatch.setattr(check.file_map, "unmapped", lambda folder: list(outside))
    stay = {"path": "/stay", "headers": {"cookie": "sid=s1; keep=k1; bound=b2"}}
    pages = SimpleNamespace(reports=[{}, {}, {"token": "t1", "idb": "r1"}], requests=[stay, stay, {"path": "/again"}])
    site = SimpleNamespace(pages=pages, plain=SimpleNamespace(requests=list(plain)),
                           bound=SimpleNamespace(cookies=list(bound), refused=[]))
    sizes = dict(zip(("before_bytes", "after_bytes"), compacted))
    return check.judged({"digest": before, "compacted": sizes, "bound": 1}, {"digest": after}, site, None)


def digest(*facts: dict, keys: str = "p" * 64) -> dict:
    return {"storage": {FRAME: {"keys": keys}}, "connections": list(facts)}


BOTH = (fact("strict_transport"), fact("alternative_service"))


def test_facts_written_after_the_first_digest_are_no_difference(monkeypatch):
    assert all(judged(monkeypatch, digest(BOTH[0]), digest(*BOTH)).values())


def test_values_sealed_by_the_computer_are_found(tmp_path):
    network = tmp_path / "Default" / "Network"
    network.mkdir(parents=True)

    def fill(name: str, table: str, column: str, value: bytes) -> None:
        with contextlib.closing(sqlite3.connect(network / name)) as database:
            database.execute(f"CREATE TABLE {table} ({column} BLOB)")
            database.execute(f"INSERT INTO {table} VALUES (?)", (value,))
            database.commit()

    fill("Cookies", "cookies", "encrypted_value", b"l10 sealed")
    assert failed(check.under_the_data_key(tmp_path)) == ["the session's key under the data key"]
    fill("Device Bound Sessions", "dbsc_session_tbl", "proto", b"\x0a\x04 a key of the TPM")
    assert failed(check.under_the_data_key(tmp_path)) == ["the session's key under the data key"]
    (network / "Device Bound Sessions").unlink()
    fill("Device Bound Sessions", "dbsc_session_tbl", "proto", b"\x0a\x04l10 sealed")
    assert failed(check.under_the_data_key(tmp_path)) == []


def failed(checks: dict[str, bool]) -> list[str]:
    return [name for name, passed in checks.items() if not passed]


def test_every_rule_names_its_own_failure(monkeypatch):
    lost = judged(monkeypatch, digest(*BOTH), digest(BOTH[0]))
    assert failed(lost) == ["remembered connections moved"]
    whole = digest(*BOTH)
    assert failed(judged(monkeypatch, whole, whole, compacted=(3_000_000, 3_000_000))) == [
        "the deleted records left the disk"]
    assert failed(judged(monkeypatch, whole, whole, plain=[{"path": "/again"}])) == ["HTTPS at once"]
    assert failed(judged(monkeypatch, whole, whole, outside=["Default/x"])) == ["no file outside the map"]
    assert failed(judged(monkeypatch, whole, whole, bound=["b1"])) == ["the bound session renewed with its key"]
    unpartitioned = digest(*BOTH, keys=check.hashlib.sha256(f"ls:{FRAME}\n".encode()).hexdigest())
    assert failed(judged(monkeypatch, unpartitioned, unpartitioned)) == [
        "the frame's storage is a partition of its own"]
