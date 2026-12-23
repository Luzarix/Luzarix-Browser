//! Secrets of the service in `secrets.bin`, protected for the current user (DPAPI; Keychain at the macOS stage):
//! profile data keys, the transfer key, proxy passwords and API tokens. Values leave only as [`Secret`].

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_diag::Secret;
use lb_profile_schema::ProfileId;
use serde::{Deserialize, Serialize};

use crate::atomic_write::{read_with_fallback, write_atomic};
use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;

const ENTROPY: &[u8] = b"luzarix-browser/secrets/1";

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

fn unseal(sealed: &[u8]) -> StoreResult<SecretFile> {
    let plain = lb_platform::protect::unprotect(sealed, ENTROPY)
        .map_err(|error| StoreError::Protection(error.to_string()))?;
    serde_json::from_slice(&plain)
        .map_err(|_| StoreError::Protection("secrets.bin is damaged".into()))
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

    fn load(&self) -> StoreResult<SecretFile> {
        let path = self.layout.secrets();
        if !path.exists() && !crate::atomic_write::previous_of(&path).exists() {
            return Ok(SecretFile::default());
        }
        let sealed = read_with_fallback(&path, |sealed| unseal(sealed).is_ok())?;
        unseal(&sealed)
    }

    fn save(&self, file: &SecretFile) -> StoreResult<()> {
        let plain =
            serde_json::to_vec(file).map_err(|error| StoreError::Format(error.to_string()))?;
        let sealed = lb_platform::protect::protect(&plain, ENTROPY)
            .map_err(|error| StoreError::Protection(error.to_string()))?;
        Ok(write_atomic(&self.layout.secrets(), &sealed)?)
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
