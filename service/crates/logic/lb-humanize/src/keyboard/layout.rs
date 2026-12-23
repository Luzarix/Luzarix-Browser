//! How a character is typed on the profile's keyboard, by the layout of the device catalogue: the key, with Shift or
//! AltGr where the character is above it, after a dead key where the layout makes it of two. A character the layout
//! has no key for is typed on the American one, as a person who switches layouts does.

use lb_catalog::records::keyboard::{TypedKey, Typing};
use lb_profile_schema::device::os::OsName;

const AMERICAN: &str = "en-US";
/// `KeyboardEvent.key` of a dead key.
const DEAD: &str = "Dead";

/// One press of a writing key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyPress {
    /// The physical key; absent when another layout types it and the engine finds it by `key`.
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
}

impl Keyboard {
    /// The keyboard `layout` (`de-DE`); one the catalogue does not know types as the American one.
    pub fn of(layout: &str) -> Keyboard {
        let typing = |layout: &str| {
            let catalog = lb_catalog::builtin::catalog().ok()?;
            let record = catalog.keyboard(OsName::Windows, layout)?;
            record.typing.as_ref()
        };
        let american = typing(AMERICAN);
        Keyboard {
            own: typing(layout).or(american),
            american,
        }
    }

    /// The presses that type `c`; none when no key gives it (an emoji, Chinese).
    pub fn presses(&self, c: char) -> Option<Vec<KeyPress>> {
        if c == ' ' {
            return Some(vec![space()]);
        }
        let own = self.own?;
        if let Some((code, _, level)) = key_of(own, c, false) {
            return Some(vec![press(Some(code), c.to_string(), level)]);
        }
        if let Some(both) = composed(own, c) {
            return Some(both);
        }
        let (_, _, level) = key_of(self.american?, c, false)?;
        Some(vec![press(None, c.to_string(), level)])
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
            ("fr-FR", '^', vec!["BracketLeft=Dead", "Space= "]),
            ("ru-RU", 'ф', vec!["KeyA=ф"]),
            ("ru-RU", ',', vec!["Shift+Slash=,"]),
            ("ru-RU", 'Q', vec!["Shift+=Q"]),
            ("xx-XX", 'a', vec!["KeyA=a"]),
        ] {
            assert_eq!(typed(layout, c), expected, "{c} on {layout}");
        }
        assert!(Keyboard::of("en-US").presses('你').is_none());
    }
}
