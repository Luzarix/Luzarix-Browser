//! Chrome's own tables: the interface locales it ships and the accept languages each starts with.

/// Interface locale → `IDS_ACCEPT_LANGUAGES` (Chromium 159, `components/strings/components_locale_settings_*.xtb`;
/// compared with Chrome for Testing 159 started in these languages). Only locales whose pack Chrome ships.
const ACCEPT_LANGUAGES: &[(&str, &str)] = &[
    ("ar", "ar,en-US,en"),
    ("bg", "bg-BG,bg"),
    ("bn", "bn-IN,bn,en-US,en"),
    ("ca", "ca-ES,ca"),
    ("cs", "cs-CZ,cs"),
    ("da", "da-DK,da,en-US,en"),
    ("de", "de-DE,de,en-US,en"),
    ("el", "el-GR,el"),
    ("en-GB", "en-GB,en-US,en"),
    ("en-US", "en-US,en"),
    ("es", "es-ES,es"),
    ("es-419", "es-419,es"),
    ("et", "et-EE,et,en-US,en"),
    ("fi", "fi-FI,fi,en-US,en"),
    ("fil", "fil,fil-PH,tl,en-US,en"),
    ("fr", "fr-FR,fr,en-US,en"),
    ("gu", "gu-IN,gu,hi-IN,hi,en-US,en"),
    ("he", "he-IL,he,en-US,en"),
    ("hi", "hi-IN,hi,en-US,en"),
    ("hr", "hr-HR,hr,en-US,en"),
    ("hu", "hu-HU,hu,en-US,en"),
    ("id", "id-ID,id,en-US,en"),
    ("it", "it-IT,it,en-US,en"),
    ("ja", "ja,en-US,en"),
    ("kn", "kn-IN,kn,en-US,en"),
    ("ko", "ko-KR,ko,en-US,en"),
    ("lt", "lt,en-US,en,ru,pl"),
    ("lv", "lv-LV,lv,en-US,en"),
    ("ml", "ml-IN,ml,en-US,en"),
    ("mr", "mr-IN,mr,hi-IN,hi,en-US,en"),
    ("nb", "nb-NO,nb,no,nn,en-US,en"),
    ("nl", "nl-NL,nl,en-US,en"),
    ("pl", "pl-PL,pl,en-US,en"),
    ("pt-BR", "pt-BR,pt,en-US,en"),
    ("pt-PT", "pt-PT,pt,en-US,en"),
    ("ro", "ro-RO,ro,en-US,en"),
    ("ru", "ru-RU,ru,en-US,en"),
    ("sk", "sk-SK,sk,cs,en-US,en"),
    ("sl", "sl-SI,sl,en-GB,en"),
    ("sr", "sr-RS,sr,en-US,en"),
    ("sv", "sv-SE,sv,en-US,en"),
    ("ta", "ta-IN,ta,en-US,en"),
    ("te", "te-IN,te,hi-IN,hi,en-US,en"),
    ("th", "th-TH,th"),
    ("tr", "tr-TR,tr,en-US,en"),
    ("uk", "uk-UA,uk,en-US,en"),
    ("vi", "vi-VN,vi,fr-FR,fr,en-US,en"),
    ("zh-CN", "zh-CN,zh"),
    ("zh-TW", "zh-TW,zh,en-US,en"),
];

const DEFAULT: &str = "en-US";

fn shipped(tag: &str) -> Option<&'static str> {
    ACCEPT_LANGUAGES
        .iter()
        .map(|(locale, _)| *locale)
        .find(|locale| locale.eq_ignore_ascii_case(tag))
}

/// The locale Chrome runs its interface in for a language of the system (`de-AT` → `de`, `es-MX` → `es-419`,
/// `en-AU` → `en-GB`), as its `l10n_util` resolves it; `en-US` for a language it has no pack of.
pub fn interface_locale(language: &str) -> &'static str {
    if let Some(exact) = shipped(language) {
        return exact;
    }
    let base = language.split('-').next().unwrap_or_default();
    let lower = language.to_ascii_lowercase();
    match base.to_ascii_lowercase().as_str() {
        // Plain "en" is American; every other English is British to Chrome.
        "en" if lower != "en" => "en-GB",
        "es" if lower != "es-es" => "es-419",
        "pt" if lower == "pt" => "pt-BR",
        "pt" => "pt-PT",
        "zh" if ["hant", "hk", "mo"].iter().any(|part| lower.contains(part)) => "zh-TW",
        "zh" => "zh-CN",
        "no" | "nn" => "nb",
        "iw" => "he",
        "tl" => "fil",
        other => shipped(other).unwrap_or(DEFAULT),
    }
}

/// The accept languages Chrome starts with in an interface locale, comma-separated.
pub fn accept_languages(interface: &str) -> &'static str {
    ACCEPT_LANGUAGES
        .iter()
        .find(|(locale, _)| *locale == interface)
        .map_or("en-US,en", |(_, languages)| languages)
}
