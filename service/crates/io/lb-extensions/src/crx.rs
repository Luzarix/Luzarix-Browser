//! A `.crx` file: `Cr24`, format version 3, the length of the header, the header, then a zip. As in Chrome
//! (`components/crx_file`), every signature in the header must hold for the whole file and one of them must be of the
//! key that gives the id.

use std::fs::File;
use std::io::Read;

use lb_profile_schema::start::ExtensionId;
use rsa::pkcs8::DecodePublicKey;
use rsa::signature::Verifier;
use sha2::{Digest, Sha256};

use crate::error::{ExtensionError, ExtensionProblem, ExtensionResult};
use crate::identity::{id_from_hash, id_of};
use crate::protobuf::fields;
use crate::tree::MAX_ARCHIVE;

/// First bytes of a CRX file.
pub const MAGIC: &[u8; 4] = b"Cr24";

const VERSION: u32 = 3;
const MAX_HEADER: u32 = 1 << 20;
const MAX_PROOFS: usize = 16;
const SIGNED_DATA: &[u8] = b"CRX3 SignedData\0";

/// Fields of `CrxFileHeader`, `AsymmetricKeyProof` and `SignedData`.
const RSA_PROOF: u64 = 2;
const EC_PROOF: u64 = 3;
const SIGNED_HEADER: u64 = 10_000;
const PROOF_KEY: u64 = 1;
const PROOF_SIGNATURE: u64 = 2;
const CRX_ID: u64 = 1;

/// SHA-256 of the key the Chrome Web Store signs every package with.
const STORE_KEY: [u8; 32] = [
    0x61, 0xf7, 0xf2, 0xa6, 0xbf, 0xcf, 0x74, 0xcd, 0x0b, 0xc1, 0xfe, 0x24, 0x97, 0xcc, 0x9b, 0x04,
    0x25, 0x4c, 0x65, 0x8f, 0x79, 0xf2, 0x14, 0x53, 0x92, 0x86, 0x7e, 0xa8, 0x36, 0x63, 0x67, 0xcf,
];

/// What a checked CRX file says about its zip.
#[derive(Clone, PartialEq, Eq)]
pub struct Signed {
    /// Id of the extension.
    pub id: ExtensionId,
    /// The key the id comes from.
    pub key: Vec<u8>,
    /// The Chrome Web Store signed it.
    pub from_store: bool,
    signed: Vec<u8>,
    zip_at: usize,
}

impl Signed {
    /// The zip the signatures cover: the very bytes that were checked, not the file again.
    pub fn zip(&self) -> &[u8] {
        self.signed.get(self.zip_at..).unwrap_or_default()
    }
}

impl std::fmt::Debug for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Signed")
            .field("id", &self.id)
            .field("from_store", &self.from_store)
            .finish_non_exhaustive()
    }
}

struct Proof<'a> {
    key: &'a [u8],
    signature: &'a [u8],
    elliptic: bool,
}

fn refused(message: &str) -> ExtensionError {
    ExtensionError::new(
        ExtensionProblem::Signature,
        format!("the CRX file {message}"),
    )
}

fn unreadable(error: &std::io::Error) -> ExtensionError {
    ExtensionError::io("the CRX file", error)
}

/// Reads `file` and checks its signatures.
pub fn verify(mut file: File) -> ExtensionResult<Signed> {
    let size = file.metadata().map_err(|e| unreadable(&e))?.len();
    if size > MAX_ARCHIVE {
        return Err(ExtensionError::new(
            ExtensionProblem::Limits,
            "the CRX file is larger than 256 MiB",
        ));
    }
    let header = read_header(&mut file)?;
    let (proofs, data) = proofs_of(&header).ok_or_else(|| refused("has a damaged header"))?;
    let id = fields(data)
        .and_then(|all| all.into_iter().find(|(number, _)| *number == CRX_ID))
        .map(|(_, id)| id)
        .filter(|id| id.len() == 16)
        .map(id_from_hash)
        .ok_or_else(|| refused("names no extension id"))?;
    let (signed, zip_at) = signed_bytes(data, file)?;
    if !proofs.iter().all(|proof| holds(proof, &signed)) {
        return Err(refused("has a signature that does not match its content"));
    }
    let own = proofs
        .iter()
        .find(|proof| id_of(proof.key) == id)
        .ok_or_else(|| refused("is not signed by the key its id comes from"))?;
    Ok(Signed {
        id,
        key: own.key.to_vec(),
        from_store: proofs
            .iter()
            .any(|proof| Sha256::digest(proof.key).as_slice() == STORE_KEY),
        signed,
        zip_at,
    })
}

fn read_header(reader: &mut impl Read) -> ExtensionResult<Vec<u8>> {
    let mut start = [0u8; 12];
    reader
        .read_exact(&mut start)
        .map_err(|_| refused("is cut short"))?;
    let word =
        |at: usize| u32::from_le_bytes([start[at], start[at + 1], start[at + 2], start[at + 3]]);
    if &start[..4] != MAGIC {
        return Err(refused("does not begin as one"));
    }
    if word(4) != VERSION {
        return Err(refused("is not in the CRX3 format"));
    }
    if word(8) > MAX_HEADER {
        return Err(refused("has a header of more than 1 MiB"));
    }
    let mut header = vec![0u8; word(8) as usize];
    reader
        .read_exact(&mut header)
        .map_err(|_| refused("is cut short"))?;
    Ok(header)
}

/// The proofs and the signed header data. A header with the marks of a zip's directory is refused: a zip reader would
/// see another archive than the signed one.
fn proofs_of(header: &[u8]) -> Option<(Vec<Proof<'_>>, &[u8])> {
    let marks: [&[u8]; 3] = [b"PK\x05\x06", b"PK\x06\x07", b"PK\x06\x06"];
    if header.windows(4).any(|part| marks.contains(&part)) {
        return None;
    }
    let mut proofs = Vec::new();
    let mut signed = None;
    for (number, bytes) in fields(header)? {
        match number {
            RSA_PROOF | EC_PROOF => proofs.push(proof_of(bytes, number == EC_PROOF)?),
            SIGNED_HEADER => signed = Some(bytes),
            _ => {}
        }
    }
    (!proofs.is_empty() && proofs.len() <= MAX_PROOFS).then_some((proofs, signed?))
}

fn proof_of(bytes: &[u8], elliptic: bool) -> Option<Proof<'_>> {
    let all = fields(bytes)?;
    let part = |wanted: u64| all.iter().find(|(number, _)| *number == wanted);
    Some(Proof {
        key: part(PROOF_KEY)?.1,
        signature: part(PROOF_SIGNATURE)?.1,
        elliptic,
    })
}

/// The bytes every signature covers, and where the zip starts in them.
fn signed_bytes(data: &[u8], zip: File) -> ExtensionResult<(Vec<u8>, usize)> {
    let mut signed = SIGNED_DATA.to_vec();
    signed.extend_from_slice(&(data.len() as u32).to_le_bytes());
    signed.extend_from_slice(data);
    let zip_at = signed.len();
    zip.take(MAX_ARCHIVE)
        .read_to_end(&mut signed)
        .map_err(|e| unreadable(&e))?;
    Ok((signed, zip_at))
}

/// RSA (1024 to 8192 bits, PKCS #1 v1.5) or P-256, both over SHA-256.
fn holds(proof: &Proof<'_>, signed: &[u8]) -> bool {
    let matches = if proof.elliptic {
        let key = p256::ecdsa::VerifyingKey::from_public_key_der(proof.key).ok();
        let signature = p256::ecdsa::Signature::from_der(proof.signature).ok();
        key.zip(signature)
            .map(|(key, signature)| key.verify(signed, &signature).is_ok())
    } else {
        let key = rsa::pkcs1v15::VerifyingKey::<Sha256>::from_public_key_der(proof.key).ok();
        let signature = rsa::pkcs1v15::Signature::try_from(proof.signature).ok();
        key.zip(signature)
            .map(|(key, signature)| key.verify(signed, &signature).is_ok())
    };
    matches == Some(true)
}
