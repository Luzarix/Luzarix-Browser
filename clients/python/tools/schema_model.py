"""The named types of the API schema, sorted for code generation: the definitions that method params and results and
event payloads reach, each in the group that alone uses it (`common` when several do), every group ordered so that a
definition follows what it refers to."""

from __future__ import annotations

# Event prefixes that belong to the group of the methods.
GROUP_OF_PREFIX = {"profile": "profiles", "page": "pages", "download": "downloads", "dialog": "dialogs",
                   "engine": "engines", "proxy": "proxies"}
COMMON = "common"


def ref_name(node: dict) -> str:
    return node["$ref"].rsplit("/", 1)[-1]


def references(node) -> list[str]:
    """The definitions `node` names, in the order they appear."""
    if isinstance(node, dict):
        found = [ref_name(node)] if "$ref" in node else []
        for value in node.values():
            found += references(value)
        return found
    if isinstance(node, list):
        return [name for value in node for name in references(value)]
    return []


def _users(schema: dict) -> dict[str, set[str]]:
    """For every reachable definition, the groups that reach it."""
    definitions, users = schema["$defs"], {}
    for table in ("x-lba-methods", "x-lba-events"):
        for method, entry in schema[table].items():
            prefix = method.split(".")[0]
            group = GROUP_OF_PREFIX.get(prefix, prefix)
            waiting = references(entry)
            while waiting:
                name = waiting.pop()
                if group not in users.setdefault(name, set()):
                    users[name].add(group)
                    waiting += references(definitions[name])
    return users


def grouped(schema: dict) -> list[tuple[str, list[str]]]:
    """(group, definition names) with `common` first."""
    definitions, users = schema["$defs"], _users(schema)
    members: dict[str, list[str]] = {}
    for name in sorted(users):
        groups = users[name]
        members.setdefault(next(iter(groups)) if len(groups) == 1 else COMMON, []).append(name)

    def ordered(names: list[str]) -> list[str]:
        out: list[str] = []
        seen: set[str] = set()

        def visit(name: str) -> None:
            if name in seen or name not in names:
                return
            seen.add(name)
            for other in references(definitions[name]):
                visit(other)
            out.append(name)

        for name in names:
            visit(name)
        return out

    groups = sorted(members, key=lambda group: (group != COMMON, group))
    return [(group, ordered(members[group])) for group in groups]
