//! The proxy list (`proxies.json`). Passwords never live here: they are in the secrets.

use std::sync::{Mutex, PoisonError};

use lb_api::methods::proxies::info::ProxyCheck;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::atomic_write::{is_json, read_with_fallback, write_atomic};
use crate::error::{StoreError, StoreResult};
use crate::layout::StoreLayout;

/// A stored proxy (without its password).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProxyRecord {
    /// Id.
    pub id: Uuid,
    /// Name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `http`, `https`, `socks4`, `socks4a` or `socks5`.
    pub protocol: String,
    /// Host.
    pub host: String,
    /// Port.
    pub port: u16,
    /// User name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// Tags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// URL that changes the exit IP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate_url: Option<String>,
    /// The last check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_check: Option<ProxyCheck>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyFile {
    format: String,
    proxies: Vec<ProxyRecord>,
}

const FORMAT: &str = "lb-proxies/1";

/// The proxy list of a data folder.
#[derive(Debug)]
pub struct ProxyStore {
    layout: StoreLayout,
    /// Serialises read-modify-write of the file.
    changing: Mutex<()>,
}

impl ProxyStore {
    /// The proxy list of `layout`.
    pub fn new(layout: StoreLayout) -> ProxyStore {
        ProxyStore {
            layout,
            changing: Mutex::new(()),
        }
    }

    /// Every proxy.
    pub fn all(&self) -> StoreResult<Vec<ProxyRecord>> {
        let path = self.layout.proxies();
        if !path.exists() && !crate::atomic_write::previous_of(&path).exists() {
            return Ok(Vec::new());
        }
        let file: ProxyFile = serde_json::from_slice(&read_with_fallback(&path, is_json)?)
            .map_err(|error| StoreError::Format(format!("proxies.json: {error}")))?;
        if file.format != FORMAT {
            return Err(StoreError::Format(format!(
                "proxies.json: format {}",
                file.format
            )));
        }
        Ok(file.proxies)
    }

    fn save(&self, proxies: Vec<ProxyRecord>) -> StoreResult<()> {
        let file = ProxyFile {
            format: FORMAT.to_string(),
            proxies,
        };
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|error| StoreError::Format(error.to_string()))?;
        Ok(write_atomic(&self.layout.proxies(), &bytes)?)
    }

    /// Adds or replaces a proxy (by id).
    pub fn put(&self, record: ProxyRecord) -> StoreResult<()> {
        self.put_many(vec![record])
    }

    /// Adds or replaces proxies (by id) with one write.
    pub fn put_many(&self, records: Vec<ProxyRecord>) -> StoreResult<()> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = self.all()?;
        all.retain(|existing| records.iter().all(|r| r.id != existing.id));
        all.extend(records);
        self.save(all)
    }

    /// Stores the last check of a proxy.
    pub fn set_check(&self, id: Uuid, check: ProxyCheck) -> StoreResult<()> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = self.all()?;
        let record = all
            .iter_mut()
            .find(|r| r.id == id)
            .ok_or_else(|| StoreError::NotFound(format!("proxy {id}")))?;
        record.last_check = Some(check);
        self.save(all)
    }

    /// Removes a proxy.
    pub fn remove(&self, id: Uuid) -> StoreResult<ProxyRecord> {
        let _changing = self.changing.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = self.all()?;
        let position = all
            .iter()
            .position(|r| r.id == id)
            .ok_or_else(|| StoreError::NotFound(format!("proxy {id}")))?;
        let removed = all.remove(position);
        self.save(all)?;
        Ok(removed)
    }
}
