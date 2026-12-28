"""Ed25519 signatures of release manifests (`docs/reference/engines.md`): over the canonical JSON of the manifest without its
`signature` member (members sorted, no insignificant whitespace, UTF-8).
"""

from __future__ import annotations

import base64
import json

from cryptography.exceptions import InvalidSignature
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey, Ed25519PublicKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat

UNSIGNED = {"algorithm": "ed25519", "public_key": base64.b64encode(bytes(32)).decode(),
            "value": base64.b64encode(bytes(64)).decode()}


def canonical_bytes(manifest: dict) -> bytes:
    body = {key: value for key, value in manifest.items() if key != "signature"}
    return json.dumps(body, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")


def sign(manifest: dict, private_seed: bytes) -> dict:
    """The manifest with its signature, made with the 32-byte Ed25519 private seed."""
    key = Ed25519PrivateKey.from_private_bytes(private_seed)
    public = key.public_key().public_bytes(Encoding.Raw, PublicFormat.Raw)
    signature = key.sign(canonical_bytes(manifest))
    return dict(manifest, signature={"algorithm": "ed25519", "public_key": base64.b64encode(public).decode(),
                                     "value": base64.b64encode(signature).decode()})


def verify(manifest: dict, trusted_public_key: bytes | None = None) -> bool:
    """Whether the signature is valid (and made by `trusted_public_key`, when given). Without a trusted key the check
    proves integrity only: anyone can sign with their own key."""
    signature = manifest.get("signature", {})
    try:
        public = base64.b64decode(signature["public_key"])
        value = base64.b64decode(signature["value"])
        if public == bytes(32):
            # The "unsigned" placeholder: a small-order point, for which the all-zero signature verifies for about
            # one message in eight. Never a valid signer.
            return False
        if trusted_public_key is not None and public != trusted_public_key:
            return False
        Ed25519PublicKey.from_public_bytes(public).verify(value, canonical_bytes(manifest))
        return True
    except (KeyError, ValueError, InvalidSignature):
        return False
