"""Asks the DNS endpoint of a gateway beside the engine, to tell apart why Chrome's own DNS client left a name to its
fallback: the endpoint was slow or silent for a while (`Watch`), or the resolver has no good answer for that very name
(`answers`), which would send Chrome to its fallback on any network."""

from __future__ import annotations

import secrets
import socket
import struct
import threading
import time
from concurrent.futures import ThreadPoolExecutor

KINDS = {"A": 1, "AAAA": 28, "HTTPS": 65}
CODES = {0: "ok", 2: "server failure", 3: "no such name", 5: "refused"}
# As long as Chrome's client waits for a name.
PATIENCE = 12
GOOD = {"ok", "no such name"}


def query(number: int, name: str, kind: int) -> bytes:
    """A DNS question that asks for recursion."""
    labels = b"".join(bytes([len(label)]) + label.encode("ascii") for label in name.rstrip(".").split("."))
    return struct.pack(">6H", number, 0x0100, 1, 0, 0, 0) + labels + b"\0" + struct.pack(">HH", kind, 1)


def ask(endpoint: tuple[str, int], name: str, kind: int = 1, patience: float = PATIENCE) -> tuple[str, float]:
    """What `endpoint` says of `name` ("silent" without an answer), and the seconds it took."""
    number, begun = secrets.randbelow(65536), time.monotonic()
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as asker:
        asker.settimeout(patience)
        try:
            asker.sendto(query(number, name, kind), endpoint)
            answer = asker.recv(4096)
        except OSError:
            return "silent", time.monotonic() - begun
    code = answer[3] & 0x0F if len(answer) >= 12 and answer[:2] == struct.pack(">H", number) else -1
    return CODES.get(code, f"code {code}"), time.monotonic() - begun


def answers(endpoint: tuple[str, int], names: list[str]) -> dict[str, dict[str, str]]:
    """What the resolver says of each of `names`, by kind of question."""
    def of(name: str) -> dict[str, str]:
        return {kind: ask(endpoint, name, number)[0] for kind, number in KINDS.items()}
    with ThreadPoolExecutor(16) as together:
        return dict(zip(names, together.map(of, names)))


def unanswerable(found: dict[str, dict[str, str]]) -> set[str]:
    """The names the resolver itself fails for; silence is the endpoint's fault."""
    return {name for name, kinds in found.items() if {"server failure", "refused"} & set(kinds.values())}


class Watch:
    """Asks for a name nobody asked before, once a second, until it is closed; keeps the slow answers."""

    SLOW = 1.0

    def __init__(self, endpoint: tuple[str, int]):
        self.endpoint, self.begun = endpoint, time.monotonic()
        self.asked, self.slow, self._over = 0, [], threading.Event()
        self._thread = threading.Thread(target=self._look, daemon=True)
        self._thread.start()

    def _look(self) -> None:
        while not self._over.wait(1):
            at = time.monotonic() - self.begun
            said, took = ask(self.endpoint, f"{secrets.token_hex(6)}.example.com")
            self.asked += 1
            if took > self.SLOW or said not in GOOD:
                self.slow.append({"at": round(at, 1), "took": round(took, 1), "said": said})

    def close(self) -> dict:
        self._over.set()
        self._thread.join(PATIENCE + 2)
        return {"asked": self.asked, "slow": self.slow}
