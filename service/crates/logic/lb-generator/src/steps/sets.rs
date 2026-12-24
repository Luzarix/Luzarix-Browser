//! Font and voice sets of the OS and display language: the language's own, else one of the same language elsewhere
//! (`es-MX` → `es-ES`), else the OS's English set, which every Windows has.

use lb_catalog::Catalog;
use lb_catalog::records::Record;
use lb_profile_schema::catalog_ref::CatalogRef;
use lb_profile_schema::device::os::OsName;

use crate::error::{GenerateResult, missing};

fn newest<'a, R: Record>(records: &'a [R], id: &str) -> Option<&'a R> {
    records
        .iter()
        .filter(|r| r.id().0 == id)
        .max_by_key(|r| r.version())
}

/// The first set whose id starts with `start` (`windows-11/es-`), in the catalogue's order.
fn of_language<'a, R: Record>(records: &'a [R], start: &str) -> Option<&'a R> {
    let first = records.iter().find(|r| r.id().0.starts_with(start))?;
    newest(records, &first.id().0)
}

fn reference<R: Record>(
    records: &[R],
    os: OsName,
    language: &str,
    what: &str,
) -> GenerateResult<CatalogRef> {
    let prefix = super::os::prefix(os);
    let base = language.split('-').next().unwrap_or(language);
    let found = newest(records, &format!("{prefix}/{language}"))
        .or_else(|| of_language(records, &format!("{prefix}/{base}-")))
        .or_else(|| newest(records, &format!("{prefix}/en-US")));
    let record = found.ok_or_else(|| missing(what, &format!("{prefix}/{language}")))?;
    Ok(CatalogRef {
        set: record.id().clone(),
        version: record.version(),
    })
}

/// The `fonts` reference.
pub fn fonts(catalog: &Catalog, os: OsName, language: &str) -> GenerateResult<CatalogRef> {
    reference(&catalog.font_sets, os, language, "font set")
}

/// The `voices` reference.
pub fn voices(catalog: &Catalog, os: OsName, language: &str) -> GenerateResult<CatalogRef> {
    reference(&catalog.voice_sets, os, language, "voice set")
}
