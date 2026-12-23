//! Which characters need Shift: every capital, and the symbols a layout has above its keys. The engine finds the key
//! itself; the schedule holds Shift around it, as a typist does.

/// Symbols above the keys of the US layout.
const US: &str = "~!@#$%^&*()_+{}|:\"<>?";
/// Symbols above the keys of the Russian layout.
const RUSSIAN: &str = "!\"№;%:?*()_+/,";

/// Whether `c` is typed with Shift on `layout` (`en-US`, `ru-RU`).
pub fn needs_shift(c: char, layout: &str) -> bool {
    if c.is_alphabetic() {
        return c.is_uppercase();
    }
    US.contains(c) || (layout.starts_with("ru") && RUSSIAN.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitals_and_symbols_above_the_keys_need_shift() {
        for (c, us, russian) in [
            ('a', false, false),
            ('A', true, true),
            ('Ж', true, true),
            ('1', false, false),
            ('!', true, true),
            ('@', true, true),
            (',', false, true),
            ('.', false, false),
            (';', false, true),
            (' ', false, false),
        ] {
            assert_eq!(needs_shift(c, "en-US"), us, "{c} on en-US");
            assert_eq!(needs_shift(c, "ru-RU"), russian, "{c} on ru-RU");
        }
    }
}
