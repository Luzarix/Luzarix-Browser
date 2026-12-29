//! Secrets of the service in `secrets.bin`, protected for the current user (DPAPI; Keychain at the macOS stage):
//! profile data keys, the transfer key, proxy passwords and API tokens. Values leave only as [`Secret`].
//!
//! In a portable data folder the file is not protected: that protection holds on one computer only, and the folder has
//! to open on any. Whoever has the folder has what is in it, as with every portable program (ADR 0028).

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_diag::Secret;
use lb_profile_schema::ProfileId;
use serde::{Deserialize, Serialize};

use crate::atomic_write::{read_with_fallback, write_twice};
use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;

const ENTROPY: &[u8] = b"luzarix-browser/secrets/1";

/// The first line of the file of a portable folder; the document follows as it is.
const PORTABLE: &[u8] = b"luzarix-browser/secrets/portable/1\n";

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretFile {
    #[serde(default)]
    profile_keys: BTreeMap<String, String>,
    #[serde(default)]
    proxy_passwords: BTreeMap<String, String>,
    #[serde(default)]
    tokens: BTreeMap<String, String>,
}

/// The secrets of a data folder.
#[derive(Debug)]
pub struct SecretStore {
    layout: StoreLayout,
    /// Serialises every read and read-modify-write of the file: two profiles that start together each add their key to
    /// the same file, and without this one key would overwrite the other.
    changing: Mutex<()>,
}

/// The secrets of a file of either kind.
fn unseal(sealed: &[u8]) -> StoreResult<SecretFile> {
    let read = |plain: &[u8]| {
        serde_json::from_slice(plain)
            .map_err(|_| StoreError::Protection("secrets.bin is damaged".into()))
    };
    if let Some(plain) = sealed.strip_prefix(PORTABLE) {
        return read(plain);
    }
    let plain = lb_platform::protect::unprotect(sealed, ENTROPY)
        .map_err(|error| StoreError::Protection(error.to_string()))?;
    read(&plain)
}

impl SecretStore {
    /// The secrets of `layout`.
    pub fn new(layout: StoreLayout) -> SecretStore {
        SecretStore {
            layout,
            changing: Mutex::new(()),
        }
    }

    fn changing(&self) -> MutexGuard<'_, ()> {
        self.changing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives the file the kind its folder needs: data that were moved into a portable folder have to open elsewhere, and
    /// those moved out of one are protected again.
    pub fn settle(&self) -> StoreResult<()> {
        let _changing = self.changing();
        let Some(sealed) = self.sealed()? else {
            return Ok(());
        };
        if sealed.starts_with(PORTABLE) == self.layout.is_portable() {
            return Ok(());
        }
        self.save(&unseal(&sealed)?)
    }

    /// The file as it is, when there is one.
    fn sealed(&self) -> StoreResult<Option<Vec<u8>>> {
        let path = self.layout.secrets();
        if !path.exists() && !crate::atomic_write::previous_of(&path).exists() {
            return Ok(None);
        }
        Ok(Some(read_with_fallback(&path, |sealed| {
            unseal(sealed).is_ok()
        })?))
    }

    fn load(&self) -> StoreResult<SecretFile> {
        match self.sealed()? {
            Some(sealed) => unseal(&sealed),
            None => Ok(SecretFile::default()),
        }
    }

    fn save(&self, file: &SecretFile) -> StoreResult<()> {
        let plain =
            serde_json::to_vec(file).map_err(|error| StoreError::Format(error.to_string()))?;
        let sealed = if self.layout.is_portable() {
            [PORTABLE, &plain].concat()
        } else {
            lb_platform::protect::protect(&plain, ENTROPY)
                .map_err(|error| StoreError::Protection(error.to_string()))?
        };
        Ok(write_twice(&self.layout.secrets(), &sealed)?)
    }

    /// The data key of a profile, created (32 random bytes) when it has none.
    pub fn profile_key(&self, id: &ProfileId) -> StoreResult<Secret<[u8; 32]>> {
        let _changing = self.changing();
        let mut file = self.load()?;
        let name = id.0.to_string();
        if let Some(text) = file.profile_keys.get(&name) {
            let bytes = STANDARD
                .decode(text)
                .map_err(|_| StoreError::Protection("bad profile key".into()))?;
            let key: [u8; 32] = bytes
                .try_into()
                .map_err(|_| StoreError::Protection("bad profile key".into()))?;
            return Ok(Secret::new(key));
        }
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).map_err(|error| StoreError::Protection(error.to_string()))?;
        file.profile_keys.insert(name, STANDARD.encode(key));
        self.save(&file)?;
        Ok(Secret::new(key))
    }

    /// Stores a profile's data key (an imported profile brings its own).
    pub fn set_profile_key(&self, id: &ProfileId, key: &Secret<[u8; 32]>) -> StoreResult<()> {
        let _changing = self.changing();
        let mut file = self.load()?;
        file.profile_keys
            .insert(id.0.to_string(), STANDARD.encode(key.expose()));
        self.save(&file)
    }

    /// Forgets a profile's data key (the profile was deleted).
    pub fn remove_profile_key(&self, id: &ProfileId) -> StoreResult<()> {
        let _changing = self.changing();
        let mut file = self.load()?;
        if file.profile_keys.remove(&id.0.to_string()).is_some() {
            self.save(&file)?;
        }
        Ok(())
    }

    /// The password of a proxy, when it has one.
    pub fn proxy_password(&self, proxy: &str) -> StoreResult<Option<Secret<String>>> {
        let _changing = self.changing();
        Ok(self
            .load()?
            .proxy_passwords
            .get(proxy)
            .cloned()
            .map(Secret::new))
    }

    /// Sets (or, with `None`, removes) the password of a proxy.
    pub fn set_proxy_password(
        &self,
        proxy: &str,
        password: Option<&Secret<String>>,
    ) -> StoreResult<()> {
        let _changing = self.changing();
        let mut file = self.load()?;
        match password {
            Some(value) => file
                .proxy_passwords
                .insert(proxy.to_string(), value.expose().clone()),
            None => file.proxy_passwords.remove(proxy),
        };
        self.save(&file)
    }

    /// Sets or removes the passwords of many proxies with one write.
    pub fn set_proxy_passwords(
        &self,
        entries: &[(String, Option<Secret<String>>)],
    ) -> StoreResult<()> {
        let _changing = self.changing();
        let mut file = self.load()?;
        for (proxy, password) in entries {
            match password {
                Some(value) => file
                    .proxy_passwords
                    .insert(proxy.clone(), value.expose().clone()),
                None => file.proxy_passwords.remove(proxy),
            };
        }
        self.save(&file)
    }

    /// The proxies that have a stored password.
    pub fn proxies_with_password(&self) -> StoreResult<std::collections::BTreeSet<String>> {
        let _changing = self.changing();
        Ok(self.load()?.proxy_passwords.into_keys().collect())
    }

    /// A named token (remote access, update channel).
    pub fn token(&self, name: &str) -> StoreResult<Option<Secret<String>>> {
        let _changing = self.changing();
        Ok(self.load()?.tokens.get(name).cloned().map(Secret::new))
    }

    /// Sets a named token.
    pub fn set_token(&self, name: &str, value: &Secret<String>) -> StoreResult<()> {
        let _changing = self.changing();
        let mut file = self.load()?;
        file.tokens.insert(name.to_string(), value.expose().clone());
        self.save(&file)
    }
}
