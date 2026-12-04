//! Values that must never reach a log, a bundle or an error message.

use std::fmt;

/// A secret value: a profile data key, a proxy password, a token. `Debug` prints `Secret(..)`; there is no
/// `Display` and no serialisation, so a secret leaves only through [`Secret::expose`], on purpose.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret<T>(T);

impl<T> Secret<T> {
    /// Wraps a value.
    pub fn new(value: T) -> Secret<T> {
        Secret(value)
    }

    /// The value, for the code that really needs it.
    pub fn expose(&self) -> &T {
        &self.0
    }

    /// The value, consuming the wrapper.
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Debug for Secret<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// How logs mention an optional secret: `"set"` or `"unset"`, never the value.
pub fn presence<T>(secret: Option<&Secret<T>>) -> &'static str {
    if secret.is_some() { "set" } else { "unset" }
}
