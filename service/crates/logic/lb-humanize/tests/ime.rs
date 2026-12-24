//! Text no key gives goes through an input method: what the page is given adds up to the text, every change of it comes
//! with a key, and the keys are the ones a person presses.

use lb_api::common::input::{InputEvent, KeyAction, KeyEvent};
use lb_humanize::noise::Noise;
use lb_humanize::{Point, Preset, Schedule};
use lb_profile_schema::Seed;

fn events(text: &str, layout: &str) -> Vec<InputEvent> {
    let noise = Noise::for_schedule(&Seed::from_bytes([7; Seed::LEN]), 1);
    let start = Point::at(0.0, 0.0);
    let mut schedule = Schedule::new(Preset::natural(), noise, start).on_layout(layout);
    schedule.type_text(text, false);
    let (events, _) = schedule.finish();
    events.into_iter().map(|e| e.event).collect()
}

fn presses(events: &[InputEvent]) -> impl Iterator<Item = &KeyEvent> {
    events.iter().filter_map(|event| match event {
        InputEvent::Key(key) if key.action == KeyAction::Down => Some(key),
        _ => None,
    })
}

/// The text field after `events`, as a page has it.
fn written(events: &[InputEvent]) -> String {
    let mut text = String::new();
    let mut composition = String::new();
    for event in events {
        match event {
            InputEvent::Text(committed) => {
                composition.clear();
                text.push_str(&committed.text);
            }
            InputEvent::Key(key) if key.action == KeyAction::Down => {
                let value = key.key.as_deref().unwrap_or_default();
                if let Some(ime) = &key.ime {
                    if let Some(commit) = &ime.commit {
                        composition.clear();
                        text.push_str(commit);
                    }
                    composition = ime.composition.clone().unwrap_or(composition);
                }
                if key.ime.as_ref().is_none_or(|ime| ime.passes) {
                    text.push_str(match value {
                        "Enter" => "\n",
                        _ if value.chars().count() == 1 => value,
                        _ => "",
                    });
                }
            }
            _ => {}
        }
    }
    assert!(composition.is_empty(), "nothing stays composed");
    text
}

#[test]
fn the_page_gets_the_text() {
    for (text, layout) in [
        ("日本語を話す。コーヒーとお茶", "ja-JP"),
        ("今日は２時に会いましょう！", "en-US"),
        ("你好，世界！我们去吃饭。", "zh-CN"),
        ("“你好”——他说……", "zh-CN"),
        ("你好，世界！", "zh-TW"),
        ("안녕하세요, 세계? 좋은 닭이다", "ko-KR"),
        ("ㅋㅋㅋ 네", "en-US"),
        ("Hello мир 世界 한글 ok\n", "de-DE"),
        ("龘 and 魑魅", "ja-JP"),
        ("한글😀", "ko-KR"),
    ] {
        assert_eq!(written(&events(text, layout)), text, "{text} on {layout}");
    }
}

#[test]
fn every_change_has_its_key() {
    let codes = |text: &str, layout: &str| {
        let events = events(text, layout);
        let texts = events.iter().filter(|e| matches!(e, InputEvent::Text(_)));
        assert_eq!(texts.count(), 0, "{text} is typed by keys");
        presses(&events)
            .map(|key| key.code.clone().unwrap_or_default())
            .collect::<Vec<_>>()
            .join(" ")
    };
    // もと, を, the characters, Enter.
    let japanese = codes("本を", "ja-JP");
    assert_eq!(japanese, "KeyM KeyO KeyT KeyO KeyW KeyO Space Enter");
    let taiwan = codes("你", "zh-TW");
    assert_eq!(taiwan, "KeyS KeyU Digit3 Enter");
    let korean = codes("한 ", "en-US");
    assert_eq!(korean, "KeyG KeyK KeyS Space");
}

#[test]
fn a_key_of_the_method_stays_its_own_until_released() {
    let events = events("한 ", "ko-KR");
    let of = |code: &str, action: KeyAction| {
        events.iter().find_map(|event| match event {
            InputEvent::Key(key) if key.code.as_deref() == Some(code) && key.action == action => {
                Some(key.ime.clone())
            }
            _ => None,
        })
    };
    let kept = of("KeyS", KeyAction::Up).flatten().expect("the method's");
    assert!(!kept.passes && kept.composition.is_none());
    let space = of("Space", KeyAction::Down)
        .flatten()
        .expect("ends the syllable");
    assert_eq!((space.commit.as_deref(), space.passes), (Some("한"), true));
    assert_eq!(of("Space", KeyAction::Up), Some(None));
}
