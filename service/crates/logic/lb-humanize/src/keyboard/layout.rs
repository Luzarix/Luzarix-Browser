//! How a character is typed on the profile's keyboard, by the layout of the device catalogue: the key, with Shift or
//! AltGr where the character is above it, after a dead key where the layout makes it of two. A character the layout
//! has no key for is typed on the American one, else on one of its script (plain or with Shift), as a person who
//! switches layouts does.

use lb_catalog::records::keyboard::{TypedKey, Typing};
use lb_profile_schema::device::os::OsName;

use crate::ime::Method;

const AMERICAN: &str = "en-US";
/// Layouts a person adds for the characters of another script or language, the commonest first.
const OTHERS: [&str; 24] = [
    "ru-RU", "uk-UA", "be-BY", "kk-KZ", "sr-RS", "bg-BG", "el-GR", "he-IL", "ar-SA", "th-TH",
    "hi-IN", "ka-GE", "de-DE", "fr-FR", "es-ES", "pt-BR", "pl-PL", "tr-TR", "cs-CZ", "hu-HU",
    "ro-RO", "sv-SE", "hr-HR", "vi-VN",
];
/// `KeyboardEvent.key` of a dead key.
const DEAD: &str = "Dead";

/// One press of a writing key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPress {
    /// The physical key; absent for a key the engine finds by its name.
    pub code: Option<String>,
    /// `KeyboardEvent.key`: the character, `Dead` for a dead key.
    pub key: String,
    /// Shift is held.
    pub shift: bool,
    /// AltGr is held.
    pub alt_graph: bool,
}

/// A keyboard with the profile's layout.
#[derive(Debug, Clone, Copy)]
pub struct Keyboard {
    own: Option<&'static Typing>,
    american: Option<&'static Typing>,
    method: Option<Method>,
}

impl Keyboard {
    /// The keyboard `layout` (`de-DE`); one the catalogue does not know types as the American one.
    pub fn of(layout: &str) -> Keyboard {
        let american = typing(AMERICAN);
        Keyboard {
            own: typing(layout).or(american),
            american,
            method: Method::of(layout),
        }
    }

    /// The input method of its computer.
    pub fn method(&self) -> Option<Method> {
        self.method
    }

    /// The presses that type `c`; none when no key gives it (an emoji, Chinese).
    pub fn presses(&self, c: char) -> Option<Vec<KeyPress>> {
        if c == ' ' {
            return Some(vec![space()]);
        }
        let mut near = [self.own, self.american].into_iter().flatten();
        near.find_map(|typing| direct(typing, c).or_else(|| composed(typing, c)))
            .or_else(|| {
                let mut others = OTHERS.into_iter().filter_map(typing);
                others.find_map(|typing| direct(typing, c).filter(|keys| !keys[0].alt_graph))
            })
    }

    /// The key an input method knows by the character `c` (`\n` for Enter), where the American keyboard has it when
    /// `american`.
    pub fn key(&self, c: char, american: bool) -> Option<KeyPress> {
        let own = self.own.filter(|_| !american);
        match c {
            ' ' => Some(space()),
            '\n' => Some(press(Some("Enter"), "Enter".into(), 0)),
            _ => [own, self.american]
                .into_iter()
                .flatten()
                .find_map(|typing| direct(typing, c)?.pop()),
        }
    }

    /// The letters of the keys `codes`, in the case and the layout `letter` is typed in.
    pub(super) fn letters_of(
        &self,
        letter: char,
        codes: impl Fn(&str) -> Vec<&'static str>,
    ) -> Vec<char> {
        let layouts = [self.own, self.american];
        let Some((typing, code, level)) = layouts.into_iter().flatten().find_map(|typing| {
            key_of(typing, letter, false).map(|(code, _, level)| (typing, code, level))
        }) else {
            return Vec::new();
        };
        codes(code)
            .into_iter()
            .filter_map(|code| *typing.keys.get(code)?.types.get(level)?)
            .filter(|c| c.is_alphabetic())
            .collect()
    }
}

/// What the keys of `layout` type, when the catalogue knows it.
fn typing(layout: &str) -> Option<&'static Typing> {
    let catalog = lb_catalog::builtin::catalog().ok()?;
    let record = catalog.keyboard(OsName::Windows, layout)?;
    record.typing.as_ref()
}

fn space() -> KeyPress {
    press(Some("Space"), " ".into(), 0)
}

/// Levels of a key: Shift adds one, AltGr two.
fn press(code: Option<&str>, key: String, level: usize) -> KeyPress {
    KeyPress {
        code: code.map(str::to_string),
        key,
        shift: level & 1 != 0,
        alt_graph: level & 2 != 0,
    }
}

/// The key with `c` on its lowest level, among the dead or the plain ones.
fn key_of(typing: &Typing, c: char, dead: bool) -> Option<(&str, &TypedKey, usize)> {
    (0..4).find_map(|level| {
        let mut keys = typing.keys.iter();
        keys.find(|(_, key)| {
            key.types.get(level) == Some(&Some(c)) && key.dead.contains(&level) == dead
        })
        .map(|(code, key)| (code.as_str(), key, level))
    })
}

/// The key that gives `c` by itself.
fn direct(typing: &Typing, c: char) -> Option<Vec<KeyPress>> {
    let (code, _, level) = key_of(typing, c, false)?;
    Some(vec![press(Some(code), c.to_string(), level)])
}

/// A dead key and the one after it that together give `c` (`^`, `e` → `ê`; `^`, Space → `^`).
fn composed(typing: &Typing, c: char) -> Option<Vec<KeyPress>> {
    typing.dead.iter().find_map(|(accent, made)| {
        let (code, _, level) = key_of(typing, *accent, true)?;
        let first = press(Some(code), DEAD.into(), level);
        let (base, _) = made.iter().find(|(_, given)| **given == c)?;
        let second = if *base == ' ' {
            space()
        } else {
            let (code, _, level) = key_of(typing, *base, false)?;
            press(Some(code), base.to_string(), level)
        };
        Some(vec![first, second])
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(layout: &str, c: char) -> Vec<String> {
        let presses = Keyboard::of(layout).presses(c).unwrap_or_default();
        let name = |p: KeyPress| {
            let held = format!(
                "{}{}",
                if p.shift { "Shift+" } else { "" },
                if p.alt_graph { "AltGr+" } else { "" }
            );
            format!("{held}{}={}", p.code.unwrap_or_default(), p.key)
        };
        presses.into_iter().map(name).collect()
    }

    #[test]
    fn characters_are_typed_where_the_layout_has_them() {
        for (layout, c, expected) in [
            ("en-US", 'a', vec!["KeyA=a"]),
            ("en-US", '@', vec!["Shift+Digit2=@"]),
            ("de-DE", 'z', vec!["KeyY=z"]),
            ("de-AT", '@', vec!["AltGr+KeyQ=@"]),
            ("fr-FR", '1', vec!["Shift+Digit1=1"]),
            ("fr-FR", 'ê', vec!["BracketLeft=Dead", "KeyE=e"]),
            ("fr-FR", '^', vec!["AltGr+Digit9=^"]),
            ("fr-FR", '¨', vec!["Shift+BracketLeft=Dead", "Space= "]),
            ("ru-RU", 'ф', vec!["KeyA=ф"]),
            ("ru-RU", ',', vec!["Shift+Slash=,"]),
            ("ru-RU", 'Q', vec!["Shift+KeyQ=Q"]),
            ("fr-FR", 'ж', vec!["Semicolon=ж"]),
            ("en-US", 'ñ', vec!["Semicolon=ñ"]),
            ("xx-XX", 'a', vec!["KeyA=a"]),
        ] {
            assert_eq!(typed(layout, c), expected, "{c} on {layout}");
        }
        assert!(Keyboard::of("en-US").presses('你').is_none());
        let bracket = Keyboard::of("ja-JP")
            .key('[', false)
            .and_then(|key| key.code);
        assert_eq!(bracket.as_deref(), Some("BracketRight"));
    }
}
