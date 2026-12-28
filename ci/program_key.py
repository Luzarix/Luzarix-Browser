"""The update key of the program (manager, `lbd`, `lbctl`, `lb-mcp`) and its signatures in minisign's format, as Tauri's
updater reads them. The key is derived from the release seed (`LB_RELEASE_SEED`, `engine/build/ci_release.py`): one
secret signs engines and programs, yet neither signature can stand for the other. Its public half stands here: a program
is built without the secret, and only the last job of a release sees it (`ci/release.py`).

A signature binds the version: the updater refuses an installer signed for another version than the one announced.
"""

from __future__ import annotations

import base64
import hashlib
import time

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.hashes import SHA256
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

PURPOSE = b"luzarix-browser program update key v1"
KEY_KIND = b"Ed"
HASHED_KIND = b"ED"   # the signature is over the BLAKE2b hash of the file
# The key of the published versions, as `minisign -P` takes it (docs/development/installer.md).
PUBLISHED = "RWSGzp/sxvZC9S80XqFYpRn3hDRCoHJ6fo8EbWKyGu18xXfRI75pW0Ow"


def update_key(seed: bytes) -> Ed25519PrivateKey:
    if len(seed) != 32:
        raise ValueError("the release seed has 32 bytes")
    return Ed25519PrivateKey.from_private_bytes(HKDF(SHA256(), 32, salt=None, info=PURPOSE).derive(seed))


def raw_public(key: Ed25519PrivateKey) -> bytes:
    return key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)


def published_public() -> bytes:
    """The public key of the published versions."""
    return base64.b64decode(PUBLISHED)[len(KEY_KIND) + 8:]


def key_id(public: bytes) -> bytes:
    return hashlib.blake2b(public, digest_size=8).digest()


def _text(value: bytes) -> str:
    return base64.b64encode(value).decode("ascii")


def public_text(public: bytes) -> str:
    """The public key as `plugins.updater.pubkey` of the Tauri configuration wants it."""
    number = int.from_bytes(key_id(public), "little")
    lines = [f"untrusted comment: minisign public key: {number:016X}", _text(KEY_KIND + key_id(public) + public)]
    return _text(("\n".join(lines) + "\n").encode())


def signature_text(key: Ed25519PrivateKey, content: bytes, name: str, version: str, at: int | None = None) -> str:
    """The signature of an installer as `updates.json` carries it."""
    public = raw_public(key)
    signature = key.sign(hashlib.blake2b(content, digest_size=64).digest())
    comment = f"timestamp:{int(time.time()) if at is None else at}\tfile:{name}\tversion:{version}"
    lines = ["untrusted comment: signature of Luzarix Browser", _text(HASHED_KIND + key_id(public) + signature),
             f"trusted comment: {comment}", _text(key.sign(signature + comment.encode()))]
    return _text(("\n".join(lines) + "\n").encode())


def signed_version(public: bytes, text: str, content: bytes) -> str | None:
    """The version `content` was signed for, checked as the updater of an installed program does it; `None` when the
    signature is not of this key or not of this file."""
    _, line, comment, whole = base64.b64decode(text).decode().splitlines()
    trusted, signature = comment.removeprefix("trusted comment: "), base64.b64decode(line)
    if signature[:10] != HASHED_KIND + key_id(public):
        return None
    try:
        key = Ed25519PublicKey.from_public_bytes(public)
        key.verify(signature[10:], hashlib.blake2b(content, digest_size=64).digest())
        key.verify(base64.b64decode(whole), signature[10:] + trusted.encode())
    except InvalidSignature:
        return None
    return dict(part.split(":", 1) for part in trusted.split("\t")).get("version")
