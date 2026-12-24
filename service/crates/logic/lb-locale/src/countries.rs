//! Countries: the Windows display language and the keyboard most computers there have.
//!
//! The display language is one Windows ships a full language pack for (or its Indonesian and Vietnamese ones), so
//! Austria has `de-DE` and Mexico `es-MX`; the keyboard is the layout of a locale Windows knows (`de-CH` in
//! Switzerland). Where people work in English or type with an American keyboard, the table says so.

use lb_profile_schema::locale::CountryCode;

/// The languages of a computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Computer {
    /// The Windows display language.
    pub display: &'static str,
    /// The locale whose keyboard layout is used.
    pub keyboard: &'static str,
}

/// Display language, keyboard, countries.
const COMPUTERS: &[(&str, &str, &[&str])] = &[
    ("en-GB", "en-GB", &["GB", "GG", "IM", "JE", "MT"]),
    ("en-GB", "en-IE", &["IE"]),
    ("en-GB", "en-US", &["AU", "NZ", "ZA"]),
    ("de-DE", "de-DE", &["DE", "AT"]),
    ("de-DE", "de-CH", &["CH", "LI"]),
    ("fr-FR", "fr-CH", &["LU"]),
    (
        "fr-FR",
        "fr-FR",
        &[
            "FR", "MC", "RE", "GP", "MQ", "GF", "YT", "NC", "PF", "DZ", "MA", "TN", "SN", "CI",
            "CM", "BF", "ML", "BJ", "TG", "GA", "CG", "CD", "MG", "GN", "NE", "TD",
        ],
    ),
    ("nl-NL", "nl-NL", &["NL", "SR"]),
    ("nl-NL", "nl-BE", &["BE"]),
    ("it-IT", "it-IT", &["IT", "SM", "VA"]),
    ("es-ES", "es-ES", &["ES", "AD"]),
    (
        "es-MX",
        "es-MX",
        &[
            "MX", "AR", "CO", "CL", "PE", "VE", "EC", "GT", "CU", "BO", "DO", "HN", "PY", "SV",
            "NI", "CR", "PA", "UY",
        ],
    ),
    ("pt-BR", "pt-BR", &["BR"]),
    ("pt-PT", "pt-PT", &["PT", "AO", "MZ", "CV"]),
    ("pl-PL", "pl-PL", &["PL"]),
    ("cs-CZ", "cs-CZ", &["CZ"]),
    ("sk-SK", "sk-SK", &["SK"]),
    ("hu-HU", "hu-HU", &["HU"]),
    ("ro-RO", "ro-RO", &["RO", "MD"]),
    ("bg-BG", "bg-BG", &["BG"]),
    ("el-GR", "el-GR", &["GR", "CY"]),
    ("hr-HR", "hr-HR", &["HR", "BA"]),
    ("sl-SI", "sl-SI", &["SI"]),
    ("sr-Latn-RS", "sr-RS-latin", &["RS", "ME"]),
    ("sv-SE", "sv-SE", &["SE", "AX"]),
    ("da-DK", "da-DK", &["DK", "FO", "GL"]),
    ("nb-NO", "nb-NO", &["NO", "SJ"]),
    ("fi-FI", "fi-FI", &["FI"]),
    ("et-EE", "et-EE", &["EE"]),
    ("lv-LV", "lv-LV", &["LV"]),
    ("lt-LT", "lt-LT", &["LT"]),
    ("tr-TR", "tr-TR", &["TR"]),
    ("uk-UA", "uk-UA", &["UA"]),
    (
        "ru-RU",
        "ru-RU",
        &["RU", "BY", "KZ", "KG", "UZ", "TJ", "TM", "AM"],
    ),
    ("he-IL", "he-IL", &["IL"]),
    (
        "ar-SA",
        "ar-SA",
        &[
            "SA", "EG", "IQ", "JO", "KW", "OM", "YE", "SY", "LY", "PS", "SD",
        ],
    ),
    ("th-TH", "th-TH", &["TH"]),
    ("vi-VN", "en-US", &["VN"]),
    ("id-ID", "en-US", &["ID"]),
    ("ja-JP", "ja-JP", &["JP"]),
    ("ko-KR", "ko-KR", &["KR"]),
    ("zh-CN", "en-US", &["CN"]),
    ("zh-TW", "en-US", &["TW", "HK", "MO"]),
];

/// English on an American keyboard: the United States and every country the table does not name.
const ELSEWHERE: Computer = Computer {
    display: "en-US",
    keyboard: "en-US",
};

/// The usual computer of `country`.
pub fn computer(country: Option<&CountryCode>) -> Computer {
    country
        .and_then(|code| {
            COMPUTERS
                .iter()
                .find(|(_, _, countries)| countries.contains(&code.0.as_str()))
        })
        .map_or(ELSEWHERE, |(display, keyboard, _)| Computer {
            display,
            keyboard,
        })
}

/// The keyboard of a language alone (`de-AT` → `de-AT`, `zh-CN` → `en-US`, `ja` → `ja-JP`, `es-419` → `es-MX`): that
/// of the computers in it, else its own region's, else that of the computers that show it so, else American.
pub fn keyboard_of_language(language: &str) -> &str {
    if let Some((_, keyboard, _)) = COMPUTERS.iter().find(|(shown, _, _)| *shown == language) {
        return keyboard;
    }
    let region = language.split('-').nth(1);
    if region.is_some_and(|part| part.len() == 2 && part.bytes().all(|b| b.is_ascii_uppercase())) {
        return language;
    }
    let interface = crate::interface_locale(language);
    COMPUTERS
        .iter()
        .find(|(display, _, _)| crate::interface_locale(display) == interface)
        .map_or(ELSEWHERE.keyboard, |(_, keyboard, _)| keyboard)
}
