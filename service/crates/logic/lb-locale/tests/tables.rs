//! The languages of countries as real Chrome 159 gives them, and that every table entry leads somewhere.

use lb_locale::chrome::accept_languages;
use lb_locale::countries::keyboard_of_language;
use lb_locale::{computer, interface_locale, languages_in};
use lb_profile_schema::locale::CountryCode;

fn languages(country: &str) -> String {
    let list = languages_in(&CountryCode(country.into()));
    let tags: Vec<String> = list.0.into_iter().map(|tag| tag.0).collect();
    tags.join(",")
}

#[test]
fn languages_of_a_country_are_what_chrome_asks_for_there() {
    for (country, expected) in [
        ("US", "en-US,en"),
        ("GB", "en-GB,en-US,en"),
        ("AU", "en-GB,en-US,en"),
        ("DE", "de-DE,de,en-US,en"),
        ("AT", "de-DE,de,en-US,en"),
        ("ES", "es-ES,es"),
        ("MX", "es-419,es"),
        ("PT", "pt-PT,pt,en-US,en"),
        ("BR", "pt-BR,pt,en-US,en"),
        ("CZ", "cs-CZ,cs"),
        ("NO", "nb-NO,nb,no,nn,en-US,en"),
        ("RS", "sr-RS,sr,en-US,en"),
        ("JP", "ja,en-US,en"),
        ("SA", "ar,en-US,en"),
        ("HK", "zh-TW,zh,en-US,en"),
        ("CN", "zh-CN,zh"),
        ("ZZ", "en-US,en"),
    ] {
        assert_eq!(languages(country), expected, "{country}");
    }
}

#[test]
fn chrome_shows_the_nearest_locale_it_ships() {
    for (language, expected) in [
        ("en", "en-US"),
        ("en-US", "en-US"),
        ("en-CA", "en-GB"),
        ("es-ES", "es"),
        ("es-MX", "es-419"),
        ("es-419", "es-419"),
        ("fr-CA", "fr"),
        ("pt", "pt-BR"),
        ("pt-AO", "pt-PT"),
        ("zh", "zh-CN"),
        ("zh-Hant-HK", "zh-TW"),
        ("nn-NO", "nb"),
        ("ka-GE", "en-US"),
    ] {
        assert_eq!(interface_locale(language), expected, "{language}");
    }
}

#[test]
fn a_language_alone_has_its_keyboard() {
    for (language, expected) in [
        ("de-AT", "de-AT"),
        ("ja", "ja-JP"),
        ("ar", "ar-SA"),
        ("es-419", "es-MX"),
        ("zh-TW", "en-US"),
        ("en-GB", "en-GB"),
        ("sr", "sr-RS-latin"),
        ("en", "en-US"),
        ("ka", "en-US"),
    ] {
        assert_eq!(keyboard_of_language(language), expected, "{language}");
    }
}

/// Every display language of the table has its own pack in Chrome, and its languages start with it.
#[test]
fn every_country_of_the_table_has_its_own_language_in_chrome() {
    for country in [
        "CZ", "EE", "GR", "HR", "ID", "IL", "KR", "LT", "SI", "TH", "UA", "VN",
    ] {
        let display = computer(Some(&CountryCode(country.into()))).display;
        let base = display.split('-').next().unwrap_or_default();
        let first = accept_languages(interface_locale(display));
        assert!(
            first.starts_with(base),
            "{country}: {display} gives {first}"
        );
    }
}
