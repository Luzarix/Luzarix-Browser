"""The service's side of `lbc/1` for engine checks: a control channel, the engine started on it (offscreen, its own
host folder), `host.hello` answered, calls matched by id, events collected. Checks drive the engine the way the
service does, without the service (docs/control.md).
"""

from __future__ import annotations

import base64
import json
import os
import queue
import secrets
import subprocess
import threading
import time
from multiprocessing.connection import Listener
from pathlib import Path

from engine_session import end_processes


# A development host without a gateway runs contexts on the direct network; `contexts.open` still names one.
NO_GATEWAY = {"gateway": "127.0.0.1:1", "token": "check"}


def open_params(profile: str, model: dict, user_data: Path, urls: list[str], network: dict | None = None,
                restore_session: bool = True, data_key: bytes | None = None) -> dict:
    """`contexts.open` params as the service sends them (docs/control.md)."""
    key = data_key if data_key is not None else secrets.token_bytes(32)
    return {"profile": profile, "model": model, "network": network or NO_GATEWAY,
            "data_key": base64.b64encode(key).decode(),
            "paths": {"user_data": str(user_data), "downloads": str(user_data.parent / "downloads")},
            "settings": {"window_mode": "offscreen", "restore_session": restore_session, "urls": urls}}


class EngineError(Exception):
    """An `lbc/1` error answer: `kind` and message."""

    def __init__(self, kind: str, message: str):
        super().__init__(f"{kind}: {message}")
        self.kind = kind


class Host:
    """One engine host on a control channel. `host_dir` is the host's own user data folder (not a profile)."""

    def __init__(self, exe: Path, host_dir: Path, args: list[str] | None = None, env: dict[str, str] | None = None):
        self.exe, self.host_dir = exe, host_dir
        self.args = args if args is not None else ["--luzarix-window=offscreen"]
        self.env = env or {}
        self.channel = rf"\\.\pipe\luzarix-check-{secrets.token_hex(8)}"
        self.events: queue.Queue = queue.Queue()
        self.hello: dict = {}
        self._waiting: dict[int, queue.Queue] = {}
        self._next_id = 100
        self._lock = threading.Lock()
        self._connection = None

    def start(self, timeout: float = 60) -> dict:
        """Starts the engine and waits for `host.ready`; returns the `host.hello` params."""
        token = secrets.token_hex(16)
        listener = Listener(self.channel, family="AF_PIPE")
        environment = {**os.environ, **self.env, "LUZARIX_BROWSER_CONTROL_CHANNEL": self.channel,
                       "LUZARIX_BROWSER_CONTROL_TOKEN": token}
        command = [str(self.exe), "--do-not-de-elevate", "--no-first-run", f"--user-data-dir={self.host_dir}",
                   *self.args]
        subprocess.Popen(command, env=environment, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        accepted: queue.Queue = queue.Queue()
        threading.Thread(target=lambda: accepted.put(listener.accept()), daemon=True).start()
        try:
            self._connection = accepted.get(timeout=timeout)
        except queue.Empty:
            self.stop()
            raise TimeoutError("the engine did not connect to the control channel") from None
        threading.Thread(target=self._read, daemon=True).start()
        hello = self.wait_event("host.hello", timeout)
        if hello.get("token") != token:
            raise EngineError("refused", "wrong token")
        self._send({"jsonrpc": "2.0", "id": hello["_id"], "result": {"version": "1.0"}})
        self.wait_event("host.ready", timeout)
        self.hello = hello
        return hello

    def call(self, method: str, params: dict, timeout: float = 60):
        """Sends a request and waits for its answer; an error answer raises `EngineError`."""
        with self._lock:
            request_id, self._next_id = self._next_id, self._next_id + 1
            answer: queue.Queue = queue.Queue()
            self._waiting[request_id] = answer
        self._send({"jsonrpc": "2.0", "id": request_id, "method": method, "params": params})
        try:
            message = answer.get(timeout=timeout)
        except queue.Empty:
            raise TimeoutError(f"{method}: no answer in {timeout} s") from None
        if "error" in message:
            error = message["error"]
            raise EngineError(error.get("data", {}).get("kind", "unknown"), error.get("message", ""))
        return message.get("result")

    def wait_event(self, method: str, timeout: float = 60, where=lambda params: True) -> dict:
        """The next event `method` whose params pass `where`; other events are kept in `seen`."""
        end = time.monotonic() + timeout
        while (left := end - time.monotonic()) > 0:
            try:
                name, params = self.events.get(timeout=left)
            except queue.Empty:
                break
            if name == method and where(params):
                return params
        raise TimeoutError(f"no {method} in {timeout} s")

    def stop(self, timeout_ms: int = 10000) -> None:
        """`host.shutdown`, then ends whatever is left of the host's processes."""
        if self._connection is not None:
            try:
                self.call("host.shutdown", {"timeout_ms": timeout_ms}, timeout=timeout_ms / 1000 + 5)
            except (EngineError, TimeoutError, OSError):
                pass
            deadline = time.monotonic() + timeout_ms / 1000
            while time.monotonic() < deadline and self._alive():
                time.sleep(0.25)
        end_processes(self.host_dir.name)

    def _alive(self) -> bool:
        from engine_session import processes  # noqa: PLC0415

        return bool(processes(self.host_dir.name))

    def _send(self, message: dict) -> None:
        self._connection.send_bytes(json.dumps(message).encode("utf-8") + b"\n")

    def _read(self) -> None:
        pending = b""
        while True:
            try:
                pending += self._connection.recv_bytes()
            except (EOFError, OSError):
                self.events.put(("channel.closed", {}))
                return
            *lines, pending = pending.split(b"\n")
            for line in lines:
                if line.strip():
                    self._dispatch(json.loads(line))

    def _dispatch(self, message: dict) -> None:
        if "method" in message and "id" in message:
            self.events.put((message["method"], {**message.get("params", {}), "_id": message["id"]}))
        elif "method" in message:
            self.events.put((message["method"], message.get("params", {})))
        elif message.get("id") in self._waiting:
            self._waiting.pop(message["id"]).put(message)
