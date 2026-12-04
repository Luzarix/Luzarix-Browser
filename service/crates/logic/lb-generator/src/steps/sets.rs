//! Font and voice sets of the OS and language; the OS's English set when the language has none.

use lb_catalog::Catalog;
use lb_catalog::records::Record;
use lb_profile_schema::device::os::OsName;
use serde_json::{Value, json};

use crate::error::{GenerateResult, missing};

fn newest<'a, R: Record>(records: &'a [R], id: &str) -> Option<&'a R> {
    records
        .iter()
        .filter(|r| r.id().0 == id)
        .max_by_key(|r| r.version())
}

fn reference<R: Record>(
    records: &[R],
    os: OsName,
    language: &str,
    what: &str,
) -> GenerateResult<Value> {
    let prefix = super::os::prefix(os);
    let found = newest(records, &format!("{prefix}/{language}"))
        .or_else(|| newest(records, &format!("{prefix}/en-US")));
    let record = found.ok_or_else(|| missing(what, &format!("{prefix}/{language}")))?;
    Ok(json!({"set": record.id().0, "version": record.version()}))
}

/// The `fonts` reference.
pub fn fonts(catalog: &Catalog, os: OsName, language: &str) -> GenerateResult<Value> {
    reference(&catalog.font_sets, os, language, "font set")
}

/// The `voices` reference.
pub fn voices(catalog: &Catalog, os: OsName, language: &str) -> GenerateResult<Value> {
    reference(&catalog.voice_sets, os, language, "voice set")
}
