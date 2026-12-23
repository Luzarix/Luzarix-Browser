//! Names the catalogue takes out of what a device reports: the GPU of an ANGLE renderer string, its vendor, the
//! keyboard layout of a `getLayoutMap()` answer, and the slug an id is made of.

use std::collections::BTreeMap;

pub(crate) fn slug(text: &str) -> String {
    let lowered: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    lowered
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The GPU name of an ANGLE renderer string: `ANGLE (NVIDIA, NVIDIA GeForce GTX 1660 (0x00002184) Direct3D11 …)`
/// → `NVIDIA GeForce GTX 1660`; Metal: `ANGLE Metal Renderer: Apple M3` → `Apple M3`.
pub fn gpu_name(renderer: &str) -> String {
    let inner = renderer
        .strip_prefix("ANGLE (")
        .and_then(|r| r.split_once(", "))
        .map_or(renderer, |(_, rest)| rest);
    let inner = inner.split_once(" (0x").map_or(inner, |(name, _)| name);
    let inner = inner
        .strip_prefix("ANGLE Metal Renderer: ")
        .unwrap_or(inner);
    inner
        .split(" Direct3D")
        .next()
        .unwrap_or(inner)
        .split(", Unspecified")
        .next()
        .unwrap_or(inner)
        .trim()
        .to_string()
}

/// The vendor of an ANGLE renderer string (`ANGLE (NVIDIA, …)` → `nvidia`) or an adapter (`Intel(R) UHD` → `intel`).
pub fn gpu_vendor(name: &str) -> String {
    let inner = name
        .strip_prefix("ANGLE (")
        .map_or(name, |rest| rest.split(',').next().unwrap_or(rest));
    let first = inner.split_whitespace().next().unwrap_or_default();
    first
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect::<String>()
        .to_lowercase()
}

/// The layout a `getLayoutMap()` answer belongs to, by the letters of the first row.
pub fn layout_name(keys: &BTreeMap<String, String>) -> String {
    let key = |code: &str| keys.get(code).map(String::as_str).unwrap_or_default();
    match (key("KeyQ"), key("KeyW"), key("KeyY")) {
        ("q", "w", "y") => "en-US".into(),
        ("q", "w", "z") => "de-DE".into(),
        ("a", "z", "y") => "fr-FR".into(),
        ("й", "ц", "н") => "ru-RU".into(),
        ("й", "ц", _) => "uk-UA".into(),
        (q, w, y) => format!("other-{}", slug(&format!("{q}{w}{y}"))),
    }
}
