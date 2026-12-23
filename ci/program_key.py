"""The update key of the program (manager, `lbd`, `lbctl`, `lb-mcp`) and its signatures in minisign's format, as Tauri's
updater reads them. The key is derived from the release seed (`LB_RELEASE_SEED`, `engine/build/ci_release.py`): one
secret signs engines and programs, yet neither signature can stand for the other.

A signature binds the version: the updater refuses an installer signed for another version than the one announced.
"""

from __future__ import annotations

import base64
import hashlib
import time

from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.hashes import SHA256
from cryptography.hazmat.primitives.kdf.hkdf import HKDF
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

PURPOSE = b"luzarix-browser program update key v1"
KEY_KIND = b"Ed"
HASHED_KIND = b"ED"   # the signature is over the BLAKE2b hash of the file


def update_key(seed: bytes) -> Ed25519PrivateKey:
    if len(seed) != 32:
        raise ValueError("the release seed has 32 bytes")
    return Ed25519PrivateKey.from_private_bytes(HKDF(SHA256(), 32, salt=None, info=PURPOSE).derive(seed))


def raw_public(key: Ed25519PrivateKey) -> bytes:
    return key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)


def key_id(public: bytes) -> bytes:
    return hashlib.blake2b(public, digest_size=8).digest()


def _text(value: bytes) -> str:
    return base64.b64encode(value).decode("ascii")


def public_text(key: Ed25519PrivateKey) -> str:
    """The public key as `plugins.updater.pubkey` of the Tauri configuration wants it."""
    public = raw_public(key)
    number = int.from_bytes(key_id(public), "little")
    lines = [f"untrusted comment: minisign public key: {number:016X}", _text(KEY_KIND + key_id(public) + public)]
    return _text(("\n".join(lines) + "\n").encode())


def signature_text(key: Ed25519PrivateKey, content: bytes, name: str, version: str, at: int | None = None) -> str:
    """The signature of an installer as the update manifest carries it."""
    public = raw_public(key)
    signature = key.sign(hashlib.blake2b(content, digest_size=64).digest())
    comment = f"timestamp:{int(time.time()) if at is None else at}\tfile:{name}\tversion:{version}"
    lines = ["untrusted comment: signature of Luzarix Browser", _text(HASHED_KIND + key_id(public) + signature),
             f"trusted comment: {comment}", _text(key.sign(signature + comment.encode()))]
    return _text(("\n".join(lines) + "\n").encode())
