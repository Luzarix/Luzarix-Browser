//! age v1 encryption of a whole transfer file: to the X25519 keys of recipients, or to a passphrase (scrypt);
//! authenticated (ChaCha20-Poly1305 in 64 KiB chunks) and streamed.

use std::io::{BufRead, Read, Write};

use age::secrecy::SecretString;
use lb_diag::Secret;

use crate::error::{TransferError, TransferProblem, TransferResult};
use crate::identity::{TransferIdentity, age_recipient};

/// How a file is protected.
#[derive(Debug)]
pub enum Protect {
    /// For these recipient codes only.
    Recipients(Vec<String>),
    /// With a passphrase; `work_factor` is the scrypt `log2(N)` (None: age's default, about a second).
    Password {
        /// The passphrase.
        passphrase: Secret<String>,
        /// scrypt work factor.
        work_factor: Option<u8>,
    },
}

/// The encrypting writer over `output`.
#[allow(deprecated)] // classic X25519 recipients: see `identity::age_recipient`
pub fn encrypt<W: Write>(
    protect: &Protect,
    output: W,
) -> TransferResult<age::stream::StreamWriter<W>> {
    let encryptor = match protect {
        Protect::Recipients(codes) => {
            if codes.is_empty() {
                return Err(TransferError::new(TransferProblem::Invalid, "no recipient"));
            }
            let recipients: Vec<age::x25519::Recipient> = codes
                .iter()
                .map(|c| age_recipient(c))
                .collect::<TransferResult<_>>()?;
            age::Encryptor::with_recipients(recipients.iter().map(|r| r as &dyn age::Recipient))
                .map_err(|e| TransferError::new(TransferProblem::Invalid, e.to_string()))?
        }
        Protect::Password {
            passphrase,
            work_factor,
        } => {
            let mut recipient =
                age::scrypt::Recipient::new(SecretString::from(passphrase.expose().clone()));
            if let Some(log_n) = work_factor {
                recipient.set_work_factor(*log_n);
            }
            age::Encryptor::with_recipients(std::iter::once(&recipient as &dyn age::Recipient))
                .map_err(|e| TransferError::new(TransferProblem::Invalid, e.to_string()))?
        }
    };
    encryptor
        .wrap_output(output)
        .map_err(|e| TransferError::io("the transfer file", &e))
}

/// The decrypting reader of `input`: with the manager's key, or with `password` for a passphrase file.
pub fn decrypt<R: BufRead>(
    input: R,
    identity: &TransferIdentity,
    password: Option<&Secret<String>>,
) -> TransferResult<impl Read> {
    let decryptor = age::Decryptor::new_buffered(input)
        .map_err(|e| TransferError::rejected(format!("not a transfer file: {e}")))?;
    if decryptor.is_scrypt() {
        let password = password.ok_or_else(|| {
            TransferError::new(TransferProblem::Password, "the file needs its password")
        })?;
        let scrypt = age::scrypt::Identity::new(SecretString::from(password.expose().clone()));
        return decryptor
            .decrypt(std::iter::once(&scrypt as &dyn age::Identity))
            .map_err(|_| {
                TransferError::new(
                    TransferProblem::Password,
                    "the password does not open the file",
                )
            });
    }
    let own = identity.age_identity()?;
    decryptor
        .decrypt(std::iter::once(&own as &dyn age::Identity))
        .map_err(|e| match e {
            age::DecryptError::NoMatchingKeys => TransferError::new(
                TransferProblem::NotForThisManager,
                "the file is encrypted for another manager",
            ),
            other => TransferError::rejected(format!("the file cannot be decrypted: {other}")),
        })
}
