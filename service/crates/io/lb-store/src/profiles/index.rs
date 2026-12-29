//! The in-memory index of profiles: what lists, filters and paging need, without reading profile files.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use lb_profile_schema::device::look::{Look, Twins};
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::network::ProxyId;
use lb_profile_schema::profile::ProfileColor;
use lb_profile_schema::{Profile, ProfileId};

use super::folders::is_in;
use crate::folders::key as folder_key;

/// What the index keeps of a profile.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileRow {
    /// Id.
    pub id: ProfileId,
    /// Name.
    pub name: String,
    /// Folder.
    pub folder: Option<String>,
    /// Tags.
    pub tags: Vec<String>,
    /// Labels.
    pub labels: BTreeMap<String, String>,
    /// Notes (searched, not shown in lists).
    pub notes: String,
    /// Colour mark.
    pub color: Option<ProfileColor>,
    /// OS of the model.
    pub os: OsName,
    /// How the model looks to sites.
    pub look: Look,
    /// Proxy.
    pub proxy: Option<ProxyId>,
    /// Revision.
    pub revision: u64,
}

impl ProfileRow {
    /// The row of a profile.
    pub fn of(profile: &Profile) -> ProfileRow {
        ProfileRow {
            id: profile.id,
            name: profile.name.0.clone(),
            folder: (profile.folder.as_ref())
                .map(|folder| folder.0.clone())
                .filter(|folder| !folder.trim().is_empty()),
            tags: profile.tags.iter().map(|t| t.0.clone()).collect(),
            labels: profile
                .labels
                .iter()
                .map(|(k, v)| (k.0.clone(), v.0.clone()))
                .collect(),
            notes: profile.notes.clone(),
            color: profile.color,
            os: profile.device.os.name,
            look: Look::of(&profile.device),
            proxy: profile.network.proxy,
            revision: profile.revision,
        }
    }

    fn sort_key(&self) -> (String, ProfileId) {
        (self.name.to_lowercase(), self.id)
    }
}

/// Filters and the page of a list.
#[derive(Debug, Clone, Default)]
pub struct ListQuery {
    /// Only these ids (for example the running ones), when given.
    pub ids: Option<BTreeSet<ProfileId>>,
    /// Labels that must all match.
    pub labels: BTreeMap<String, String>,
    /// Folder, in any spelling.
    pub folder: Option<String>,
    /// Tags that must all be present.
    pub tags: Vec<String>,
    /// Text in the name, notes or tags (case-insensitive).
    pub search: Option<String>,
    /// Continue after this cursor.
    pub after: Option<String>,
    /// Rows per page.
    pub limit: usize,
}

/// One page of a list.
#[derive(Debug, Clone)]
pub struct ListPage {
    /// The rows.
    pub rows: Vec<ProfileRow>,
    /// Matching rows in all pages.
    pub total: usize,
    /// Cursor of the next page.
    pub next: Option<String>,
}

/// The index: rows by id, ordered by (lowercase name, id).
#[derive(Debug, Default)]
pub struct ProfileIndex {
    pub(super) rows: HashMap<ProfileId, ProfileRow>,
    order: BTreeSet<(String, ProfileId)>,
}

impl ProfileIndex {
    /// Adds or replaces a row.
    pub fn insert(&mut self, row: ProfileRow) {
        if let Some(old) = self.rows.remove(&row.id) {
            self.order.remove(&old.sort_key());
        }
        self.order.insert(row.sort_key());
        self.rows.insert(row.id, row);
    }

    /// Removes a row.
    pub fn remove(&mut self, id: &ProfileId) -> Option<ProfileRow> {
        let row = self.rows.remove(id)?;
        self.order.remove(&row.sort_key());
        Some(row)
    }

    /// The row of an id.
    pub fn get(&self, id: &ProfileId) -> Option<&ProfileRow> {
        self.rows.get(id)
    }

    /// The id of the profile with this name, ignoring case.
    pub fn find_name(&self, name: &str) -> Option<ProfileId> {
        let key = name.to_lowercase();
        let (found, id) = self
            .order
            .range((key.clone(), ProfileId(uuid::Uuid::nil()))..)
            .next()?;
        (*found == key).then_some(*id)
    }

    /// Every id, in list order.
    pub fn ids(&self) -> Vec<ProfileId> {
        self.order.iter().map(|key| key.1).collect()
    }

    /// Profiles whose network uses `proxy`.
    pub fn using_proxy(&self, proxy: &ProxyId) -> Vec<ProfileId> {
        self.rows
            .values()
            .filter(|row| row.proxy.as_ref() == Some(proxy))
            .map(|row| row.id)
            .collect()
    }

    /// The profiles, but `own`, that sites can take for the same computer as one with `look` behind `proxy` (`None`:
    /// this computer's own address).
    pub fn twins(&self, look: &Look, proxy: Option<&ProxyId>, own: Option<&ProfileId>) -> Twins {
        let mut twins = Twins::default();
        for row in self.rows.values().filter(|row| Some(&row.id) != own) {
            twins.count(look, &row.look, row.proxy.as_ref() == proxy);
        }
        twins
    }

    /// Number of rows.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// No rows.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// A page of the rows that match `query`.
    pub fn list(&self, query: &ListQuery) -> ListPage {
        let start = query.after.as_deref().and_then(decode_cursor);
        let folder = query.folder.as_deref().map(folder_key);
        let matching = self
            .order
            .iter()
            .filter_map(|key| self.rows.get(&key.1))
            .filter(|row| folder.as_ref().is_none_or(|key| is_in(row, key)))
            .filter(|row| matches(row, query));
        let mut total = 0;
        let mut rows = Vec::new();
        let mut next = None;
        for row in matching {
            total += 1;
            if start.as_ref().is_some_and(|after| row.sort_key() <= *after) {
                continue;
            }
            if rows.len() < query.limit.max(1) {
                rows.push(row.clone());
            } else if next.is_none() {
                next = rows
                    .last()
                    .map(|last: &ProfileRow| encode_cursor(&last.sort_key()));
            }
        }
        ListPage { rows, total, next }
    }
}

/// Every filter but the folder's.
fn matches(row: &ProfileRow, query: &ListQuery) -> bool {
    query.ids.as_ref().is_none_or(|ids| ids.contains(&row.id))
        && query
            .labels
            .iter()
            .all(|(key, value)| row.labels.get(key) == Some(value))
        && query.tags.iter().all(|tag| row.tags.contains(tag))
        && query.search.as_ref().is_none_or(|text| {
            let text = text.to_lowercase();
            row.name.to_lowercase().contains(&text)
                || row.notes.to_lowercase().contains(&text)
                || row
                    .tags
                    .iter()
                    .any(|tag| tag.to_lowercase().contains(&text))
        })
}

fn encode_cursor(key: &(String, ProfileId)) -> String {
    URL_SAFE_NO_PAD.encode(format!("{}\u{1f}{}", key.0, key.1.0))
}

fn decode_cursor(cursor: &str) -> Option<(String, ProfileId)> {
    let text = String::from_utf8(URL_SAFE_NO_PAD.decode(cursor).ok()?).ok()?;
    let (name, id) = text.rsplit_once('\u{1f}')?;
    Some((name.to_string(), ProfileId(id.parse().ok()?)))
}
