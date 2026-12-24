//! Input methods: Chinese, Japanese and Korean text as the keys a person presses for it, with what each key makes of
//! the composition the page sees. What Windows' own methods do — Pinyin, Bopomofo in Taiwan, Latin letters to kana,
//! the two-set Korean keyboard — is played, their word lists are not: words are cut by length and script.

mod bopomofo;
mod hangul;
mod kana;
mod pinyin;
mod reading;
mod readings;

use lb_api::common::input::ImeStep;

use crate::noise::Noise;

/// The input method of a keyboard (Korean text has only one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Latin letters to kana, kana to characters.
    Japanese,
    /// Chinese by Latin letters.
    Pinyin,
    /// Chinese by the symbols of Taiwan's keyboard.
    Bopomofo,
}

impl Method {
    /// The method of a computer with the keyboard `layout` (`ja-JP`); none for a language typed by its keys.
    pub fn of(layout: &str) -> Option<Method> {
        match layout {
            "zh-TW" => Some(Method::Bopomofo),
            _ if layout.starts_with("zh") => Some(Method::Pinyin),
            _ if layout.starts_with("ja") => Some(Method::Japanese),
            _ => None,
        }
    }
}

/// What the person does at a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Types the sound.
    Letter,
    /// Looks at the characters the method offers and takes them.
    Choice,
}

/// Keys by the characters they give on a Latin layout, what each makes of the composition, and what the person does.
type Keys = Vec<(char, ImeStep, Stage)>;

/// A piece of the typed text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    /// A key the method takes: the character it gives on a Latin layout (`\n` for Enter).
    Key {
        /// That character.
        key: char,
        /// The key is where the American keyboard has it, whatever the profile's layout.
        american: bool,
        /// What it makes of the composition.
        step: ImeStep,
        /// What the person does.
        stage: Stage,
    },
    /// Characters nobody knows the reading of: they come at once, as from a character table.
    Text(String),
}

/// The start of a text, as an input method types it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// How many characters it covers.
    pub length: usize,
    /// The keys.
    pub pieces: Vec<Piece>,
    /// What stays composed until the next key ends it (a Korean syllable), else empty.
    pub composed: String,
}

/// Plans the characters at the start of `text` that keys do not give; nothing when the first is an ordinary one.
pub fn plan(text: &[char], own: Option<Method>, noise: &mut Noise) -> Option<Plan> {
    let korean = text.iter().take_while(|c| hangul::writes(**c)).count();
    if korean > 0 {
        return Some(plan_korean(&text[..korean]));
    }
    let length = text.iter().take_while(|c| belongs(**c, own)).count();
    let run = &text[..length];
    let kana = |c: &char| ('ぁ'..='ヺ').contains(c);
    let method = if run.iter().any(kana) {
        Method::Japanese
    } else {
        own.unwrap_or(Method::Pinyin)
    };
    (length > 0).then(|| Plan {
        length,
        pieces: plan_run(run, method, noise),
        composed: String::new(),
    })
}

fn plan_korean(text: &[char]) -> Plan {
    let (pieces, composed) = match hangul::typed(text) {
        Some((keys, composed)) => {
            let keys = keys.into_iter().map(|(key, step)| Piece::Key {
                key,
                american: true,
                step,
                stage: Stage::Letter,
            });
            (keys.collect(), composed)
        }
        None => (vec![Piece::Text(text.iter().collect())], String::new()),
    };
    Plan {
        length: text.len(),
        pieces,
        composed,
    }
}

fn plan_run(run: &[char], method: Method, noise: &mut Noise) -> Vec<Piece> {
    let mut pieces = Vec::new();
    // Characters the Japanese method shows and the next letter keeps.
    let mut shown: Option<String> = None;
    let mut at = 0;
    while at < run.len() {
        let rest = &run[at..];
        let typed = match method {
            Method::Japanese => kana::typed(rest, &mut shown),
            Method::Pinyin => pinyin::typed(rest, noise),
            Method::Bopomofo => bopomofo::typed(rest),
        };
        if let Some((length, keys)) = typed {
            pieces.extend(keys.into_iter().map(|key| piece(key, method)));
            at += length;
            continue;
        }
        pieces.extend(shown.take().map(|text| kept(text, method)));
        pieces.push(match punctuation(rest[0], method) {
            Some(key) => piece(key, method),
            None => Piece::Text(rest[0].to_string()),
        });
        at += 1;
    }
    pieces.extend(shown.take().map(|text| kept(text, method)));
    pieces
}

fn piece((key, step, stage): (char, ImeStep, Stage), method: Method) -> Piece {
    Piece::Key {
        key,
        american: method == Method::Bopomofo,
        step,
        stage,
    }
}

/// Enter, which keeps the characters the method shows.
fn kept(text: String, method: Method) -> Piece {
    piece(('\n', commits(text), Stage::Choice), method)
}

/// A punctuation mark: its key gives it at once.
fn punctuation(c: char, method: Method) -> Option<(char, ImeStep, Stage)> {
    let key = match (method, c) {
        // Taiwan's keyboard has the sounds on the marks' own keys.
        (Method::Bopomofo, '，') => '<',
        (Method::Bopomofo, '。') => '>',
        _ => ascii_of(c, method != Method::Japanese)?,
    };
    Some((key, commits(c.to_string()), Stage::Letter))
}

/// Whether `c` is written with an input method; quotation marks and dashes are on a computer that has a Chinese one.
fn belongs(c: char, own: Option<Method>) -> bool {
    match c {
        '\u{3000}'..='\u{30FF}'
        | '\u{3400}'..='\u{9FFF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FF01}'..='\u{FF5E}'
        | '\u{20000}'..='\u{3FFFF}' => true,
        '“' | '”' | '‘' | '’' | '…' | '—' | '·' => {
            matches!(own, Some(Method::Pinyin | Method::Bopomofo))
        }
        _ => false,
    }
}

/// The character of a Latin layout on the key of a wide or a Chinese / Japanese punctuation mark.
fn ascii_of(c: char, chinese: bool) -> Option<char> {
    Some(match c {
        '、' if chinese => '\\',
        '、' => ',',
        '。' => '.',
        '「' => '[',
        '」' => ']',
        '・' => '/',
        '〜' => '~',
        '\u{3000}' => ' ',
        '《' => '<',
        '》' => '>',
        '“' | '”' => '"',
        '‘' | '’' => '\'',
        '…' => '^',
        '—' => '_',
        '·' => '`',
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(c as u32 - 0xFEE0)?,
        _ => return None,
    })
}

fn composes(text: &str) -> ImeStep {
    ImeStep {
        composition: Some(text.to_string()),
        ..ImeStep::default()
    }
}

fn commits(text: String) -> ImeStep {
    ImeStep {
        commit: Some(text),
        ..ImeStep::default()
    }
}
