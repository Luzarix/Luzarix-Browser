//! The icon of an extension as a `data:` URL, for lists of a user interface.

use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lb_transfer::paths::safe_relative;

use crate::manifest::Manifest;

/// Size a list shows an icon at on a dense screen.
const WANTED: u32 = 48;

/// Largest picture put into an answer.
const MAX_ICON: u64 = 48 << 10;

/// The icon of the extension in `folder`: the smallest one of at least 48 pixels, else the largest below.
pub fn of(folder: &Path, manifest: &Manifest) -> Option<String> {
    let (large, small): (Vec<_>, Vec<_>) =
        manifest.icons.iter().partition(|(size, _)| *size >= WANTED);
    large
        .into_iter()
        .chain(small.into_iter().rev())
        .find_map(|(_, path)| data_url(folder, path))
}

fn data_url(folder: &Path, path: &str) -> Option<String> {
    let path = path.trim_start_matches("./").trim_start_matches('/');
    if !safe_relative(path) {
        return None;
    }
    let file = folder.join(path);
    let size = std::fs::metadata(&file).ok()?.len();
    let bytes = (size <= MAX_ICON).then(|| std::fs::read(&file).ok())??;
    let kind = picture(&bytes)?;
    Some(format!(
        "data:image/{kind};base64,{}",
        STANDARD.encode(bytes)
    ))
}

/// Kind of a picture by its first bytes. SVG is not taken: Chrome does not either.
fn picture(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpeg")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("webp")
    } else if bytes.starts_with(b"GIF8") {
        Some("gif")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_are_told_by_their_bytes() {
        assert_eq!(picture(b"\x89PNG\r\n\x1a\n...."), Some("png"));
        assert_eq!(picture(b"RIFF1234WEBPVP8 "), Some("webp"));
        assert_eq!(picture(b"<svg xmlns="), None);
        assert_eq!(picture(b""), None);
    }
}
