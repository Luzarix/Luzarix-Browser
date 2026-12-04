"""Fetches the debug symbols of a released engine build into a local symbol cache, for reading a crash dump with
`cdb` / WinDbg. Crash dumps never leave the computer; only the symbols come in.

Usage: python engine/build/symbols.py <manifest url or path> --cache <folder> [--public-key <base64>]
"""

from __future__ import annotations

import argparse
import base64
from pathlib import Path

from common import log
from fetch_artifact import as_url, download_asset, read_manifest, unpack


def fetch_symbols(location: str, cache: Path, trusted_key: bytes | None = None,
                  allow_unsigned: bool = False) -> Path:
    url = as_url(location)
    manifest = read_manifest(url, trusted_key, allow_unsigned)
    archive = download_asset(url, manifest, "symbols", cache / "downloads")
    folder = unpack(archive, cache / f"{manifest['version']}-lb{manifest['build']}")
    log(f"symbols in {folder}")
    log(f"set _NT_SYMBOL_PATH=srv*{cache / 'ms'}*https://msdl.microsoft.com/download/symbols;{folder}")
    return folder


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("manifest")
    parser.add_argument("--cache", required=True)
    parser.add_argument("--public-key", help="trusted release key, base64")
    parser.add_argument("--allow-unsigned", action="store_true")
    args = parser.parse_args(argv)
    key = base64.b64decode(args.public_key) if args.public_key else None
    fetch_symbols(args.manifest, Path(args.cache), key, args.allow_unsigned)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
