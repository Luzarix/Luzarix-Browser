"""Checks the code rules of the repository (ADR 0000, rule 8) against `service/code-rules.toml`.

Rules: crate dependencies only go down the ranks; crates without unsafe rights forbid `unsafe_code`; source files
stay under the line limit; names of crates, files and items avoid the banned words. Function length is left to the
language tools (clippy, eslint, clang-tidy).

Usage: python ci/check_code_rules.py   (exit code 1 when a rule is broken)
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
SERVICE = REPO / "service"
CLIENTS = REPO / "clients"
HARNESS_DIRS = {"benches", "tests"}
SKIPPED_DIRS = {"target", "node_modules", "dist", "__pycache__", ".venv", "gen"}
FORBID_UNSAFE = "#![forbid(unsafe_code)]"
CAMEL_WORD = re.compile(r"[A-Z]+(?![a-z])|[A-Z]?[a-z0-9]+")
ITEM_PATTERNS = {
    ".rs": re.compile(
        r"\b(?:fn|mod|struct|enum|trait|type|static|union|const(?!\s+fn\b))\s+([A-Za-z_][A-Za-z0-9_]*)"
    ),
    ".py": re.compile(r"\b(?:def|class)\s+([A-Za-z_][A-Za-z0-9_]*)"),
    ".ts": re.compile(r"\b(?:function|class|interface|type|const|let)\s+([A-Za-z_$][A-Za-z0-9_$]*)"),
    ".go": re.compile(r"\b(?:func|type)\s+(?:\([^)]*\)\s*)?([A-Za-z_][A-Za-z0-9_]*)"),
}
ITEM_PATTERNS[".tsx"] = ITEM_PATTERNS[".ts"]
ALLOWED_ITEMS = {"new"}


def load_rules() -> dict:
    return tomllib.loads((SERVICE / "code-rules.toml").read_text(encoding="utf-8"))


def load_packages() -> list[dict]:
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps", "--offline"],
        cwd=SERVICE, check=True, capture_output=True, text=True, encoding="utf-8",
    ).stdout
    return json.loads(out)["packages"]


def group_of(manifest: Path) -> str:
    if manifest.resolve().is_relative_to(CLIENTS.resolve()):
        # Workspace members outside service/: the client library, and its examples, which are programs.
        return "bins" if manifest.resolve().is_relative_to((CLIENTS / "examples").resolve()) else "clients"
    parts = manifest.resolve().relative_to(SERVICE.resolve()).parts
    if parts[0] == "crates":
        return parts[1]
    if parts[0] == "bins":
        return "bins"
    if parts[0] in HARNESS_DIRS:
        return "harness"
    raise ValueError(f"package outside the known layout: {manifest}")


def check_dependencies(packages: list[dict], rules: dict) -> list[str]:
    groups = rules["groups"]
    group_by_name = {p["name"]: group_of(Path(p["manifest_path"])) for p in packages}
    errors = []
    for package in packages:
        name, group = package["name"], group_by_name[package["name"]]
        if group not in groups:
            errors.append(f"{name}: unknown group {group}")
            continue
        for dep in package["dependencies"]:
            dep_group = group_by_name.get(dep["name"])
            if dep_group is None or dep_group not in groups:
                continue
            rank, dep_rank = groups[group]["rank"], groups[dep_group]["rank"]
            same_group_allowed = dep_group == group and groups[group]["internal"]
            if dep_rank >= rank and not same_group_allowed:
                errors.append(f"{name} ({group}) -> {dep['name']} ({dep_group}): not down the ranks")
    return errors


def crate_roots(package: dict) -> list[Path]:
    kinds = {"lib", "bin", "proc-macro", "rlib"}
    return [Path(t["src_path"]) for t in package["targets"] if kinds & set(t["kind"])]


def check_unsafe(packages: list[dict], rules: dict) -> list[str]:
    allowed = set(rules["unsafe"]["crates"])
    errors = []
    for package in packages:
        group = group_of(Path(package["manifest_path"]))
        if rules["groups"].get(group, {}).get("unsafe") or package["name"] in allowed:
            continue
        for root in crate_roots(package):
            if FORBID_UNSAFE not in root.read_text(encoding="utf-8"):
                errors.append(f"{root.relative_to(REPO).as_posix()}: missing {FORBID_UNSAFE}")
    return errors


def source_files(rules: dict) -> list[Path]:
    extensions = set(rules["trees"]["extensions"])
    files = []
    for tree in rules["trees"]["paths"]:
        root = REPO / tree
        if not root.is_dir():
            continue
        for path in root.rglob("*"):
            relative = path.relative_to(REPO).parts
            if path.suffix in extensions and path.is_file() and not SKIPPED_DIRS & set(relative):
                files.append(path)
    return sorted(set(files))


def check_sizes(files: list[Path], rules: dict) -> list[str]:
    limit = rules["size"]["max_file_lines"]
    exceptions = set(rules["size"]["exceptions"])
    errors = []
    for path in files:
        relative = path.relative_to(REPO).as_posix()
        lines = path.read_text(encoding="utf-8").count("\n")
        if lines > limit and relative not in exceptions:
            errors.append(f"{relative}: {lines} lines, limit {limit}: split the file")
    return errors


def words(name: str) -> list[str]:
    return [w.lower() for part in re.split(r"[_\-.$]+", name) for w in CAMEL_WORD.findall(part)]


def banned_in(name: str, banned: set[str]) -> set[str]:
    return set(words(name)) & banned


def strip_comments_and_strings(text: str, suffix: str) -> str:
    if suffix == ".py":
        text = re.sub(r"#[^\n]*", "", text)
        text = re.sub(r'"""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'', '""', text)
    else:
        text = re.sub(r"//[^\n]*", "", text)
        text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r'"(?:\\.|[^"\\\n])*"', '""', text)


def check_names(packages: list[dict], files: list[Path], rules: dict) -> list[str]:
    banned = set(rules["names"]["banned"])
    errors = [
        f"crate {p['name']}: banned word {sorted(hit)}"
        for p in packages if (hit := banned_in(p["name"], banned))
    ]
    for path in files:
        relative = path.relative_to(REPO).as_posix()
        if hit := banned_in(path.stem, banned):
            errors.append(f"{relative}: file name has banned word {sorted(hit)}")
        pattern = ITEM_PATTERNS.get(path.suffix)
        if pattern is None:
            continue
        code = strip_comments_and_strings(path.read_text(encoding="utf-8"), path.suffix)
        for match in pattern.finditer(code):
            item = match.group(1)
            if item not in ALLOWED_ITEMS and (hit := banned_in(item, banned)):
                errors.append(f"{relative}: item `{item}` has banned word {sorted(hit)}")
    return errors


def main() -> int:
    rules = load_rules()
    packages = load_packages()
    files = source_files(rules)
    errors = (
        check_dependencies(packages, rules)
        + check_unsafe(packages, rules)
        + check_sizes(files, rules)
        + check_names(packages, files, rules)
    )
    for error in errors:
        print(f"code rule: {error}")
    print(f"code rules: {len(packages)} crates, {len(files)} files, {len(errors)} problems")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
