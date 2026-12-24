//! Every rule has its message in both languages, and no message is left without a rule.

use lb_validator::rules;
use serde_json::Value;

#[test]
fn every_message_key_has_english_and_russian_text() {
    let en: Value = serde_json::from_str(include_str!("../messages/en.json")).expect("en");
    let ru: Value = serde_json::from_str(include_str!("../messages/ru.json")).expect("ru");
    for rule in rules::all() {
        let key = rule.rule().message_key.0;
        assert!(en.get(&key).is_some() && ru.get(&key).is_some(), "{key}");
    }
    assert_eq!(en.as_object().map(|o| o.len()), Some(rules::all().len()));
    assert_eq!(ru.as_object().map(|o| o.len()), Some(rules::all().len()));
}
