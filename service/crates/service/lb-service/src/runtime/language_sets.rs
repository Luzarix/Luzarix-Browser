//! Fonts and voices of the language a profile turns out to have. A model made without a country has the English sets;
//! when the languages follow the exit (`auto`), the first look at it gives the sets of that country's Windows — a
//! German Chrome has German voices. Only when the languages themselves are resolved, only sets the generator chose (one
//! per display language), and never a locked field.

use lb_api::events::profile::ProfileUpdated;
use lb_catalog::Catalog;
use lb_generator::steps::sets;
use lb_profile_schema::catalog_ref::CatalogRef;
use lb_profile_schema::device::os::OsName;
use lb_profile_schema::locale::CountryCode;
use lb_profile_schema::{Device, Profile};

use crate::convert::summary_of;
use crate::service::Service;

/// Gives the profile the font and voice sets of `country`, when they follow its languages.
pub(super) fn follow(
    service: &Service,
    profile: &Profile,
    country: &CountryCode,
) -> Result<(), String> {
    if profile.locale.languages.value().is_some() {
        return Ok(());
    }
    let catalog = service.catalog.current();
    let language = lb_locale::computer(Some(country)).display;
    let mut device = profile.device.clone();
    choose(&mut device, &catalog, language, |path| {
        locked(profile, path)
    })?;
    if device == profile.device {
        return Ok(());
    }
    let changed = service
        .profiles
        .update(&profile.id, None, |stored| {
            stored.device.fonts = device.fonts;
            stored.device.voices = device.voices;
        })
        .map_err(|e| e.to_string())?;
    service.events.publish(&ProfileUpdated {
        profile: summary_of(service, &changed),
        by: None,
    });
    Ok(())
}

fn locked(profile: &Profile, path: &str) -> bool {
    profile.locks.iter().any(|lock| lock.0 == path)
}

fn choose(
    device: &mut Device,
    catalog: &Catalog,
    language: &str,
    locked: impl Fn(&str) -> bool,
) -> Result<(), String> {
    let os = device.os.name;
    if is_of_a_language(&device.fonts, os) && !locked("device.fonts") {
        device.fonts = sets::fonts(catalog, os, language).map_err(|e| e.0)?;
    }
    if is_of_a_language(&device.voices, os) && !locked("device.voices") {
        device.voices = sets::voices(catalog, os, language).map_err(|e| e.0)?;
    }
    Ok(())
}

/// A set the generator picks by display language (`windows-11/en-US`), not one made for a device.
fn is_of_a_language(reference: &CatalogRef, os: OsName) -> bool {
    let prefix = lb_generator::steps::os::prefix(os);
    reference
        .set
        .0
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('/'))
        .is_some_and(|language| !language.contains('/'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device() -> Device {
        let example = include_str!(
            "../../../../../../docs/reference/examples/profile-windows11-desktop.json"
        );
        let mut profile: Profile = serde_json::from_str(example).expect("the example profile");
        for reference in [&mut profile.device.fonts, &mut profile.device.voices] {
            reference.set.0 = "windows-11/en-US".into();
        }
        profile.device
    }

    #[test]
    fn sets_of_a_language_follow_the_country_unless_locked() {
        let catalog = lb_catalog::builtin::catalog().expect("the built-in catalogue");
        let mut german = device();
        choose(&mut german, catalog, "de-DE", |_| false).expect("sets");
        assert_eq!(german.fonts.set.0, "windows-11/de-DE");
        assert_eq!(german.voices.set.0, "windows-11/de-DE");
        let mut kept = device();
        choose(&mut kept, catalog, "de-DE", |path| path == "device.voices").expect("sets");
        assert_eq!(kept.voices.set.0, "windows-11/en-US");
        let mut own = device();
        own.fonts.set.0 = "my-computer".into();
        choose(&mut own, catalog, "de-DE", |_| false).expect("sets");
        assert_eq!(own.fonts.set.0, "my-computer");
    }
}
