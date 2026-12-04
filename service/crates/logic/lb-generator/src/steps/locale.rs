//! The display language of a country (the language its people's computers are most often set to).

use lb_profile_schema::locale::CountryCode;

const LANGUAGES: &[(&str, &str)] = &[
    ("US", "en-US"),
    ("GB", "en-GB"),
    ("IE", "en-GB"),
    ("AU", "en-GB"),
    ("CA", "en-US"),
    ("DE", "de-DE"),
    ("AT", "de-DE"),
    ("CH", "de-DE"),
    ("FR", "fr-FR"),
    ("BE", "fr-FR"),
    ("ES", "es-ES"),
    ("MX", "es-ES"),
    ("IT", "it-IT"),
    ("BR", "pt-BR"),
    ("PT", "pt-BR"),
    ("PL", "pl-PL"),
    ("NL", "nl-NL"),
    ("TR", "tr-TR"),
    ("UA", "uk-UA"),
    ("RU", "ru-RU"),
    ("BY", "ru-RU"),
    ("KZ", "ru-RU"),
    ("CN", "zh-CN"),
    ("TW", "zh-TW"),
    ("HK", "zh-TW"),
    ("JP", "ja-JP"),
    ("KR", "ko-KR"),
    ("SA", "ar-SA"),
    ("AE", "ar-SA"),
    ("IL", "he-IL"),
    ("IN", "en-US"),
    ("TH", "th-TH"),
];

/// The display language for `country` (English when unknown or absent).
pub fn language(country: Option<&CountryCode>) -> &'static str {
    country
        .and_then(|c| LANGUAGES.iter().find(|(code, _)| *code == c.0))
        .map_or("en-US", |(_, language)| language)
}
