//! Calls that only a program on the service's computer can make. A client that came over the network (WebSocket) has
//! no files, shared memory or programs here: such a call is refused with `not_supported` and the detail
//! [`DETAIL`] instead of a result that means nothing to it. It also keeps a stolen token away from this computer's
//! files.

use serde_json::Value;

use crate::{ErrorKind, ErrorObject};

/// `detail` of the refusal.
pub const DETAIL: &str = "local_only";

/// When a rule refuses.
#[derive(Debug, Clone, Copy)]
enum When {
    /// Always.
    Always,
    /// The params have a member at one of these JSON pointers.
    With(&'static [&'static str]),
    /// A URL at one of these JSON pointers is not a web address (a list is checked whole).
    LocalUrl(&'static [&'static str]),
    /// The member at this JSON pointer is `true`.
    On(&'static str),
    /// The client is on another computer.
    Elsewhere,
}

#[derive(Debug, Clone, Copy)]
struct Rule {
    method: &'static str,
    when: When,
    why: &'static str,
}

const fn rule(method: &'static str, when: When, why: &'static str) -> Rule {
    Rule { method, when, why }
}

const PATH: &str = "it takes a path on that computer";
const FILE: &str =
    "a file target is a path on that computer; leave `to` out to get the result in the answer";
const LOCAL_URL: &str = "only http, https and data addresses can be opened over the network";
/// CDP opens any address, `file:` too, so a profile's own settings must not switch it on either.
const CDP: &str = "its endpoint is served on 127.0.0.1";
const SECRET: &str = "the token is shown there only";

const RULES: &[Rule] = &[
    rule(
        "service.shutdown",
        When::Always,
        "a client of the network could not start the service again",
    ),
    rule("service.remote_access.token", When::Always, SECRET),
    rule("service.remote_access.replace_token", When::Always, SECRET),
    rule("engines.install", When::With(&["/dev_path"]), PATH),
    rule(
        "profiles.create",
        When::LocalUrl(&["/start/urls"]),
        LOCAL_URL,
    ),
    rule(
        "profiles.update",
        When::LocalUrl(&["/start/urls"]),
        LOCAL_URL,
    ),
    rule("profiles.create", When::On("/automation/cdp"), CDP),
    rule("profiles.update", When::On("/automation/cdp"), CDP),
    rule("profiles.export", When::Always, PATH),
    rule("profiles.import_preview", When::Always, PATH),
    rule("profiles.import", When::Always, PATH),
    rule("pages.open", When::LocalUrl(&["/url"]), LOCAL_URL),
    rule("pages.navigate", When::LocalUrl(&["/url"]), LOCAL_URL),
    rule("pages.screenshot", When::With(&["/to/file"]), FILE),
    rule("pages.pdf", When::With(&["/to/file"]), FILE),
    rule("input.drag", When::With(&["/files/0"]), PATH),
    rule("element.upload", When::Always, PATH),
    rule("element.screenshot", When::With(&["/to/file"]), FILE),
    rule(
        "frames.open",
        When::Always,
        "it shares memory with the client; use `stream.start`",
    ),
    rule("stream.start", When::With(&["/to/file"]), PATH),
    rule(
        "stream.start",
        When::Elsewhere,
        "the stream is served on 127.0.0.1",
    ),
    rule("cookies.export", When::With(&["/to/file"]), FILE),
    rule("downloads.set_dir", When::Always, PATH),
    rule("automation.cdp.enable", When::Always, CDP),
    rule("extensions.install", When::With(&["/path"]), PATH),
];

/// The refusal of a call of a network client, when the call is for programs on the service's computer only.
/// `same_computer`: the client connected from that computer.
pub fn refusal(method: &str, params: &Value, same_computer: bool) -> Option<ErrorObject> {
    RULES
        .iter()
        .filter(|rule| rule.method == method)
        .find(|rule| refuses(rule.when, params, same_computer))
        .map(|rule| refused(method, rule.why))
}

/// The refusal of `what` for the reason `why`.
pub fn refused(what: &str, why: &str) -> ErrorObject {
    let message = format!("{what} is for programs on the service's computer: {why}");
    ErrorObject::new(ErrorKind::NotSupported, message).with_detail(DETAIL)
}

/// Whether a network client can never call `method` (`session.hello` leaves it out for it).
pub fn always(method: &str) -> bool {
    RULES
        .iter()
        .any(|rule| rule.method == method && matches!(rule.when, When::Always))
}

fn refuses(when: When, params: &Value, same_computer: bool) -> bool {
    match when {
        When::Always => true,
        When::With(pointers) => pointers.iter().any(|pointer| {
            params
                .pointer(pointer)
                .is_some_and(|member| !member.is_null())
        }),
        When::LocalUrl(pointers) => pointers
            .iter()
            .filter_map(|pointer| params.pointer(pointer))
            .any(has_local_url),
        When::On(pointer) => params.pointer(pointer) == Some(&Value::Bool(true)),
        When::Elsewhere => !same_computer,
    }
}

fn has_local_url(value: &Value) -> bool {
    match value {
        Value::String(url) => !is_web_address(url),
        Value::Array(urls) => urls.iter().any(has_local_url),
        _ => false,
    }
}

/// Whether the browser would load `url` from the web (or from the address itself). A text without a scheme is left
/// to the engine, which refuses it.
fn is_web_address(url: &str) -> bool {
    // The browser's URL parser drops these before it looks for the scheme.
    let read: String = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .collect();
    let Some((scheme, _)) = read.split_once(':') else {
        return true;
    };
    let scheme = scheme.to_ascii_lowercase();
    matches!(scheme.as_str(), "http" | "https" | "data") || read.trim_end() == "about:blank"
}
