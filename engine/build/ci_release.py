"""What turns a built engine into one that people get: its build number, the note that it passed every check, the release
key and the signature of its manifest (`ci/release.py` puts it into a release), and the way back.

An engine is released only when its comparisons with Google's Chrome (ADR 0019) were made and every finding has an
answer; the manifest says how fast it reaches the profiles: `quick` when nothing at all was found, else `careful`.

The release key is the 32-byte Ed25519 seed (base64) in the environment variable `LB_RELEASE_SEED` (a repository
secret); the repository variable `LB_RELEASE_PUBLIC_KEY` (base64) says which key is the right one, so a wrong secret
stops the run before anything is published.

Usage: python engine/build/ci_release.py next-build --version <chromium version> --repository <owner/name>
       python engine/build/ci_release.py passed --package-run <id> --commit <sha> --fingerprint <folder> --out <file>
       python engine/build/ci_release.py withdraw --version <chromium version> --build <n> --reason <sentence>
                                                  --repository <owner/name>
`--commit`: what the engine was built from.
Needs the GitHub CLI (`gh`) and `GH_TOKEN`; `withdraw` changes a release, the others only read.
"""

from __future__ import annotations

import argparse
import base64
import os
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path

import ci_channel as channel
from ci_github import gh, latest_tag, releases, updates
from common import ENGINE, Pins, log, read_json, write_json
from signing import sign, verify

SEED_VARIABLE = "LB_RELEASE_SEED"
PUBLIC_VARIABLE = "LB_RELEASE_PUBLIC_KEY"
COMPARISONS = ("sources", "behaviour")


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
    one that is missing or has a finding without an answer releases nothing."""
    outcomes = [read_json(folder / f"{name}.json") for name in COMPARISONS]
    if None in outcomes:
        raise SystemExit(f"not to be released: {folder} lacks a comparison of {', '.join(COMPARISONS)}")
    if held := [finding for outcome in outcomes for finding in outcome["open"]]:
        raise SystemExit(f"not to be released: {len(held)} findings have no answer: {', '.join(held[:5])}")
    return "careful" if any(outcome["findings"] for outcome in outcomes) else "quick"


def passed(package_run: str, commit: str, fingerprint: Path) -> dict:
    """The note a release asks for: which package passed, what it was built from, how fast it may reach profiles."""
    return {"package_run": package_run, "commit": commit, "version": Pins.read().chromium,
            "inputs": channel.inputs_hash(ENGINE), "pace": pace_of(fingerprint)}


def signed(manifest: dict, seed: bytes) -> dict:
    """The manifest with its signature, proved with the public key."""
    result = sign(manifest, seed)
    if not verify(result, public_key_of(seed)):
        raise SystemExit(f"the signature of engine {manifest['version']} does not verify")
    return result


def released_now(manifest: dict, pace: str) -> dict:
    """The manifest of an engine that comes out now, whenever it was built: its share of the profiles grows from this
    time on (docs/reference/engines.md)."""
    return {**manifest, "released_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "pace": pace}


def withdraw(repository: str, version: str, build: int, reason: str) -> None:
    """Takes an engine back: no profile moves to it any more, and those on it leave with the next release."""
    tag = latest_tag(repository, releases(repository))
    current = updates(repository, tag)
    if current is None:
        raise SystemExit("nothing was released yet")
    changed = {**current, "engine": channel.engine_without(current["engine"], version, build, reason)}
    with tempfile.TemporaryDirectory() as folder:
        target = Path(folder) / channel.UPDATES_FILE
        write_json(target, changed)
        gh("release", "upload", tag, str(target), "--repo", repository, "--clobber")
    log(f"withdrawn in {tag}: engine {version}-lb{build}: {reason}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    number = commands.add_parser("next-build")
    number.add_argument("--version", required=True)
    note = commands.add_parser("passed")
    note.add_argument("--package-run", required=True)
    note.add_argument("--commit", required=True)
    note.add_argument("--fingerprint", type=Path, required=True, help="the results of the two comparisons")
    note.add_argument("--out", type=Path, required=True)
    back = commands.add_parser("withdraw")
    back.add_argument("--version", required=True)
    back.add_argument("--build", type=int, required=True)
    back.add_argument("--reason", required=True)
    for step in (number, back):
        step.add_argument("--repository", required=True)
    args = parser.parse_args(argv)
    if args.command == "next-build":
        names = [asset.name for release in releases(args.repository) for asset in release.assets]
        print(channel.next_build(args.version, names))
    elif args.command == "withdraw":
        withdraw(args.repository, args.version, args.build, args.reason)
    else:
        write_json(args.out, passed(args.package_run, args.commit, args.fingerprint))
    return 0


if __name__ == "__main__":
    sys.exit(main())
