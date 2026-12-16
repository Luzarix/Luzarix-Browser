"""Sets up the release key of the engine pipeline: the 32-byte Ed25519 seed goes straight into the repository secret
`LB_RELEASE_SEED` and its public half into the repository variable `LB_RELEASE_PUBLIC_KEY`. The seed is never printed;
the only output is the public key and the two lines to put into `service/crates/engine/lb-engine-store/src/release_keys.rs`.

Usage: python engine/build/release_key.py --repository <owner/name> --generate --backup <new file outside the repository>
       python engine/build/release_key.py --repository <owner/name> --from-file <file with the seed>
A GitHub secret cannot be read back: `--generate` also writes the seed to the backup file (create-only, not inside the
repository) — keep it in the secret store; a lost key means every installed service needs an update to trust a new one.
"""

from __future__ import annotations

import argparse
import base64
import binascii
import re
import secrets
import subprocess
import sys
from pathlib import Path

from ci_channel import channel_url
from ci_release import PUBLIC_VARIABLE, SEED_VARIABLE, public_key_of
from common import REPO, log

SEED_SIZE = 32


def _base64_any(data: bytes) -> bytes:
    """Standard or URL-safe base64, with or without padding (the Secrets vault writes `base64url`)."""
    text = data.decode("ascii")
    if not re.fullmatch(r"[A-Za-z0-9+/_-]+=*", text):
        raise ValueError("not base64")
    return base64.urlsafe_b64decode(text + "=" * (-len(text) % 4))


def parse_seed(raw: bytes) -> bytes:
    """The seed from raw bytes, base64 (either alphabet) or hex text."""
    text = raw.strip()
    if len(raw) == SEED_SIZE:
        return raw
    for decode in (_base64_any, lambda data: bytes.fromhex(data.decode())):
        try:
            seed = decode(text)
        except (ValueError, binascii.Error):
            continue
        if len(seed) == SEED_SIZE:
            return seed
    raise SystemExit(f"the file does not hold a {SEED_SIZE}-byte seed (raw, base64 or hex)")


def rust_line(public: bytes) -> str:
    return "pub const RELEASE_KEYS: &[PublicKey] = &[[" + ", ".join(f"0x{byte:02x}" for byte in public) + "]];"


def channel_line(repository: str) -> str:
    return f'pub const RELEASE_CHANNEL_URL: Option<&str> = Some("{channel_url(repository)}");'


def store(repository: str, seed: bytes, public: bytes) -> None:
    """Sends the seed to the repository secret (through stdin) and the public key to the repository variable."""
    subprocess.run(["gh", "secret", "set", SEED_VARIABLE, "--repo", repository],
                   input=base64.b64encode(seed).decode(), text=True, check=True)
    subprocess.run(["gh", "variable", "set", PUBLIC_VARIABLE, "--repo", repository, "--body",
                    base64.b64encode(public).decode()], check=True)


def write_backup(path: Path, seed: bytes) -> None:
    if REPO in path.resolve().parents:
        raise SystemExit("the backup must not be inside the repository")
    with path.open("xb") as stream:   # fails when the file exists: an earlier key is never overwritten
        stream.write(base64.b64encode(seed) + b"\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--repository", required=True)
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--generate", action="store_true")
    source.add_argument("--from-file", type=Path)
    parser.add_argument("--backup", type=Path)
    args = parser.parse_args(argv)
    if args.generate and not args.backup:
        raise SystemExit("--generate needs --backup <file>: a GitHub secret cannot be read back")
    seed = secrets.token_bytes(SEED_SIZE) if args.generate else parse_seed(args.from_file.read_bytes())
    public = public_key_of(seed)
    if args.generate:
        write_backup(args.backup, seed)
    store(args.repository, seed, public)
    log(f"release key set in {args.repository}; public key (base64): {base64.b64encode(public).decode()}")
    print(rust_line(public))
    print(channel_line(args.repository))
    return 0


if __name__ == "__main__":
    sys.exit(main())
