"""The method groups of `lba/1` as attributes: `client.profiles.start(profile="Shop")` calls `profiles.start` with the
keyword arguments as params. Only methods of the generated table (`_methods.py`, from docs/reference/api.schema.json) exist, so a
misspelt name fails at once, in the editor's completion and at run time, not at the service."""

from __future__ import annotations

from typing import Any, Callable

from ._methods import METHODS

# What an invoker does with a method name and its params: the async client returns a coroutine, the sync one the result.
Invoker = Callable[[str, dict], Any]


class Group:
    """A prefix of the method table (`profiles`, `service.settings`); attributes are its methods and sub-groups."""

    def __init__(self, invoke: Invoker, prefix: str = ""):
        self._invoke = invoke
        self._prefix = prefix

    def __getattr__(self, name: str):
        if name.startswith("_"):
            raise AttributeError(name)
        path = f"{self._prefix}.{name}" if self._prefix else name
        if path in METHODS:
            return _method(self._invoke, path)
        if any(known.startswith(path + ".") for known in METHODS):
            return Group(self._invoke, path)
        raise AttributeError(f"lba/1 has no method or group `{path}`")

    def __dir__(self):
        start = len(self._prefix) + 1 if self._prefix else 0
        return sorted({known[start:].split(".")[0] for known in METHODS if known.startswith(self._prefix)})

    def __repr__(self) -> str:
        return f"<Group {self._prefix or 'lba/1'}>"


def _method(invoke: Invoker, path: str):
    def call(**params):
        return invoke(path, params)

    call.__name__ = path.rsplit(".", 1)[-1]
    call.__qualname__ = path
    call.__doc__ = f"lba/1 `{path}`; the keyword arguments are its params (docs/reference/api.md)."
    return call
