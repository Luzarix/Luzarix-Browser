"""Publishes an engine on GitHub (plan §13.5): signs the manifest, creates the release of the build with its files and
puts the release at the head of the rolling channel `engine-channel`, whose `channel.json` the service reads. Only an
engine whose fingerprint comparisons (ADR 0019) were made and answered is published; the manifest says how fast it
reaches the profiles: `quick` when nothing at all was found, else `careful`. `withdraw` takes a release back.

The release key is the 32-byte Ed25519 seed (base64) in the environment variable `LB_RELEASE_SEED` (a repository
secret); the repository variable `LB_RELEASE_PUBLIC_KEY` (base64) says which key is the right one, so a wrong secret
stops the run before anything is published.

Usage: python engine/build/ci_release.py next-build --version <chromium version> --repository <owner/name>
       python engine/build/ci_release.py publish --package <folder> --repository <owner/name> --commit <sha>
                                                 --fingerprint <folder> [--notes <file>]
       python engine/build/ci_release.py withdraw --version <chromium version> --build <n> --reason <sentence>
                                                  --repository <owner/name>
`--commit`: what the engine was built from; the release's tag names it.
Needs the GitHub CLI (`gh`) and `GH_TOKEN` with write access to the repository's contents.
"""

from __future__ import annotations

import argparse
import base64
import json
import os
import subprocess
import sys
import tempfile
from collections.abc import Callable
from datetime import datetime, timezone
from pathlib import Path

import ci_channel as channel
from common import log, read_json, write_json
from signing import sign, verify

SEED_VARIABLE = "LB_RELEASE_SEED"
PUBLIC_VARIABLE = "LB_RELEASE_PUBLIC_KEY"
COMPARISONS = ("sources", "behaviour")


def gh(*arguments: str, check: bool = True) -> subprocess.CompletedProcess:
    return subprocess.run(["gh", *arguments], capture_output=True, text=True, check=check, encoding="utf-8")


def release_tags(repository: str) -> list[str]:
    listed = gh("release", "list", "--repo", repository, "--limit", "300", "--json", "tagName")
    return [entry["tagName"] for entry in json.loads(listed.stdout or "[]")]


def public_key_of(seed: bytes) -> bytes:
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey  # noqa: PLC0415
    from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat  # noqa: PLC0415

    return Ed25519PrivateKey.from_private_bytes(seed).public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)


def release_seed() -> tuple[bytes, bytes]:
    """The seed of the release key and its public half, checked against the published public key."""
    raw = os.environ.get(SEED_VARIABLE, "").strip()
    wanted = os.environ.get(PUBLIC_VARIABLE, "").strip()
    if not raw or not wanted:
        raise SystemExit(f"no release key: set the secret {SEED_VARIABLE} and the variable {PUBLIC_VARIABLE}")
    seed = base64.b64decode(raw)
    public = public_key_of(seed)
    if base64.b64encode(public).decode() != wanted:
        raise SystemExit(f"{SEED_VARIABLE} is not the key named by {PUBLIC_VARIABLE}: nothing is published")
    return seed, public


def pace_of(folder: Path) -> str:
    """How fast the engine reaches the profiles, by what its comparisons found (`drift_sources.py`, `drift_check.py`);
    one that is missing or has a finding without an answer publishes nothing."""
    outcomes = [read_json(folder / f"{name}.json") for name in COMPARISONS]
    if None in outcomes:
        raise SystemExit(f"nothing is published: {folder} lacks a comparison of {', '.join(COMPARISONS)}")
    if held := [finding for outcome in outcomes for finding in outcome["open"]]:
        raise SystemExit(f"nothing is published: {len(held)} findings have no answer: {', '.join(held[:5])}")
    return "careful" if any(outcome["findings"] for outcome in outcomes) else "quick"


def sign_manifest(path: Path, pace: str, seed: bytes, public: bytes) -> dict:
    """Signs the manifest file in place and proves the signature with the public key. It comes out now, whenever it was
    built: its share of the profiles grows from this time on (docs/engines.md)."""
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    manifest = {**read_json(path), "released_at": now, "pace": pace}
    signed = sign(manifest, seed)
    if not verify(signed, public):
        raise SystemExit(f"the signature of {path.name} does not verify")
    write_json(path, signed)
    return signed


def channel_list(repository: str) -> dict | None:
    """`channel.json` as it is; `None` before the first release. One that is there and cannot be read stops the run:
    made anew it would forget which releases were taken back."""
    if gh("release", "view", channel.CHANNEL_TAG, "--repo", repository, check=False).returncode != 0:
        return None
    with tempfile.TemporaryDirectory() as folder:
        gh("release", "download", channel.CHANNEL_TAG, "--repo", repository, "--pattern", channel.CHANNEL_FILE,
           "--dir", folder, check=False)
        listed = read_json(Path(folder) / channel.CHANNEL_FILE)
    if not listed:
        raise SystemExit(f"{channel.CHANNEL_FILE} of {repository} could not be read: nothing is changed")
    return listed


def update_channel(repository: str, change: Callable[[dict | None], dict]) -> None:
    """Changes `channel.json` of the `engine-channel` release (made when missing)."""
    with tempfile.TemporaryDirectory() as folder:
        target, listed = Path(folder) / channel.CHANNEL_FILE, channel_list(repository)
        write_json(target, change(listed))
        if listed:
            gh("release", "upload", channel.CHANNEL_TAG, str(target), "--repo", repository, "--clobber")
        else:
            gh("release", "create", channel.CHANNEL_TAG, str(target), "--repo", repository, "--latest=false",
               "--title", "Engine channel", "--notes", "The list of engine releases the Luzarix Browser service reads.")


def withdraw(repository: str, version: str, build: int, reason: str) -> None:
    """Takes a release back: no profile moves to it any more, and those on it leave with the next release."""
    update_channel(repository, lambda listed: channel.channel_without(listed or {}, version, build, reason))
    log(f"withdrawn {channel.release_tag(version, build)}: {reason}")


def publish(package: Path, repository: str, commit: str, fingerprint: Path, notes: Path | None) -> str:
    pace = pace_of(fingerprint)
    seed, public = release_seed()
    channel_list(repository)   # a release the channel cannot name would be out and reach nobody
    manifests = sorted(package.glob("engine-*-lb*.json"))
    if len(manifests) != 1:
        raise SystemExit(f"expected one manifest in {package}, found {len(manifests)}")
    found = channel.TAG.match(manifests[0].stem)
    version, build = found["version"], int(found["build"])
    signed = sign_manifest(manifests[0], pace, seed, public)
    tag = channel.release_tag(version, build)
    files = [str(p) for p in sorted(package.iterdir()) if p.is_file() and p.suffix in (".zip", ".json")]
    arguments = ["release", "create", tag, *files, "--repo", repository, "--target", commit,
                 "--latest=false", "--title", f"Engine {version}-lb{build}"]
    arguments += ["--notes-file", str(notes)] if notes else ["--notes", tag]
    gh(*arguments)
    update_channel(repository, lambda listed: channel.channel_with(listed, repository, version, build))
    log(f"published {tag} ({pace}): {len(signed['assets'])} assets, channel {channel.channel_url(repository)}")
    return tag


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    number = commands.add_parser("next-build")
    number.add_argument("--version", required=True)
    release = commands.add_parser("publish")
    release.add_argument("--package", type=Path, required=True)
    release.add_argument("--commit", required=True)
    release.add_argument("--fingerprint", type=Path, required=True, help="the results of the two comparisons")
    release.add_argument("--notes", type=Path)
    back = commands.add_parser("withdraw")
    back.add_argument("--version", required=True)
    back.add_argument("--build", type=int, required=True)
    back.add_argument("--reason", required=True)
    for step in (number, release, back):
        step.add_argument("--repository", required=True)
    args = parser.parse_args(argv)
    if args.command == "next-build":
        print(channel.next_build(args.version, release_tags(args.repository)))
    elif args.command == "withdraw":
        withdraw(args.repository, args.version, args.build, args.reason)
    else:
        publish(args.package, args.repository, args.commit, args.fingerprint, args.notes)
    return 0


if __name__ == "__main__":
    sys.exit(main())
