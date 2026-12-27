//! What an export of a profile would take, by part and by site, before anything is read into it.

use std::collections::BTreeMap;

use lb_formats::file_map::{FileClass, FileMap, TransferPart};

use super::ProfileSource;
use super::collect::files_under;
use crate::file_map::{builtin, classify, site_of};
use crate::import::part_name;

/// Bytes on disk of a profile, before compaction and compression.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sizes {
    /// By part.
    pub parts: BTreeMap<String, u64>,
    /// By site, of the data that leaving the site out drops.
    pub sites: BTreeMap<String, u64>,
}

impl Sizes {
    fn add(&mut self, part: TransferPart, size: usize) {
        *self.parts.entry(part_name(part)).or_default() += size as u64;
    }
}

fn documents(source: &ProfileSource, sizes: &mut Sizes) {
    sizes.add(TransferPart::Passport, source.profile_json.len());
    sizes.add(TransferPart::State, source.state_json.len());
    sizes.add(TransferPart::Key, source.key.expose().len());
    if let Some(set) = &source.gpu_set_json {
        sizes.add(TransferPart::Passport, set.len());
    }
    if let Some(proxy) = &source.proxy_json {
        sizes.add(TransferPart::Proxy, proxy.expose().len());
    }
}

fn data(source: &ProfileSource, map: &FileMap, sizes: &mut Sizes) {
    for relative in files_under(&source.user_data) {
        let Some(rule) = classify(map, &relative) else {
            continue;
        };
        if rule.class == FileClass::Local || rule.part == TransferPart::Local {
            continue;
        }
        let Ok(found) = std::fs::metadata(source.user_data.join(&relative)) else {
            continue;
        };
        // As the export decides: a cache travels as a cache whatever its part.
        let part = match rule.class {
            FileClass::Cache => TransferPart::Caches,
            _ => rule.part,
        };
        sizes.add(part, found.len() as usize);
        if let Some(site) = site_of(&relative) {
            *sizes.sites.entry(site).or_default() += found.len();
        }
    }
}

/// The sizes of `source`, every optional part counted.
pub fn sizes(source: &ProfileSource) -> Sizes {
    let mut sizes = Sizes::default();
    documents(source, &mut sizes);
    data(source, &builtin(), &mut sizes);
    sizes
}
