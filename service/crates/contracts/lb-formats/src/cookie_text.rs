//! Cookie text of `cookies.import` and `cookies.export`: JSON (a list of `Cookie` objects of `lba/1`, also the
//! exports of the common cookie extensions and automation tools: `expirationDate` / `expiry`, `httpOnly`,
//! `sameSite`, `hostOnly`, `partitionKey`) and the Netscape `cookies.txt` format (`#HttpOnly_` lines included).

use std::fmt::Write as _;

use lb_api::methods::cookies::cookie::{Cookie, CookieFormat, CookiePriority, SameSite};
use serde_json::{Map, Value};

/// An entry of the text that gave no cookie: its line (Netscape) or item (JSON), from 1, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    /// Line or item number, from 1.
    pub entry: usize,
    /// Why it was left out.
    pub reason: String,
}

/// The cookies read from a text and the entries left out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Parsed {
    /// The cookies, in the order of the text.
    pub cookies: Vec<Cookie>,
    /// Entries that gave no cookie.
    pub skipped: Vec<Skipped>,
}

/// Reads cookies from `text`; an error when the text as a whole is not of the format (JSON that does not parse).
pub fn parse(text: &str, format: CookieFormat) -> Result<Parsed, String> {
    match format {
        CookieFormat::Json => parse_json(text),
        CookieFormat::Netscape => Ok(parse_netscape(text)),
    }
}

/// Writes cookies as text of `format`.
pub fn write(cookies: &[Cookie], format: CookieFormat) -> String {
    match format {
        CookieFormat::Json => serde_json::to_string_pretty(cookies).unwrap_or_else(|_| "[]".into()),
        CookieFormat::Netscape => write_netscape(cookies),
    }
}

fn parse_json(text: &str) -> Result<Parsed, String> {
    let value: Value =
        serde_json::from_str(text.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let items = match value {
        Value::Array(items) => items,
        Value::Object(mut object) => match object.remove("cookies") {
            Some(Value::Array(items)) => items,
            _ => vec![Value::Object(object)],
        },
        _ => return Err("expected a list of cookies".into()),
    };
    let mut parsed = Parsed::default();
    for (index, item) in items.iter().enumerate() {
        match item
            .as_object()
            .ok_or_else(|| "not an object".to_string())
            .and_then(cookie_of)
        {
            Ok(cookie) => parsed.cookies.push(cookie),
            Err(reason) => parsed.skipped.push(Skipped {
                entry: index + 1,
                reason,
            }),
        }
    }
    Ok(parsed)
}

/// The first of `names` the object has.
fn field<'a>(object: &'a Map<String, Value>, names: &[&str]) -> Option<&'a Value> {
    names
        .iter()
        .find_map(|name| object.get(*name))
        .filter(|value| !value.is_null())
}

fn text_field(object: &Map<String, Value>, names: &[&str]) -> Result<Option<String>, String> {
    match field(object, names) {
        None => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{} is not text", names[0])),
    }
}

fn flag(object: &Map<String, Value>, names: &[&str]) -> bool {
    field(object, names)
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

fn cookie_of(object: &Map<String, Value>) -> Result<Cookie, String> {
    let name = text_field(object, &["name"])?.ok_or("no name")?;
    let mut domain = text_field(object, &["domain", "host"])?
        .filter(|d| !d.is_empty())
        .ok_or("no domain")?;
    match field(object, &["hostOnly", "host_only"]).and_then(Value::as_bool) {
        Some(true) => domain = domain.trim_start_matches('.').to_string(),
        Some(false) if !domain.starts_with('.') => domain.insert(0, '.'),
        _ => {}
    }
    let session = flag(object, &["session"]);
    let expires = field(object, &["expires", "expirationDate", "expiry"]).and_then(Value::as_f64);
    Ok(Cookie {
        name,
        value: text_field(object, &["value"])?.unwrap_or_default(),
        domain,
        path: text_field(object, &["path"])?
            .filter(|p| !p.is_empty())
            .unwrap_or_else(|| "/".into()),
        expires: expires.filter(|secs| *secs > 0.0 && !session),
        http_only: flag(object, &["http_only", "httpOnly"]),
        secure: flag(object, &["secure"]),
        same_site: same_site(text_field(object, &["same_site", "sameSite"])?.as_deref())?,
        priority: priority(text_field(object, &["priority"])?.as_deref())?,
        partition_key: partition_key(field(object, &["partition_key", "partitionKey"])),
        created: field(object, &["created"]).and_then(Value::as_f64),
        last_access: field(object, &["last_access"]).and_then(Value::as_f64),
    })
}

fn same_site(text: Option<&str>) -> Result<SameSite, String> {
    match text.map(str::to_ascii_lowercase).as_deref() {
        None | Some("" | "unspecified") => Ok(SameSite::Unspecified),
        Some("no_restriction" | "none") => Ok(SameSite::NoRestriction),
        Some("lax") => Ok(SameSite::Lax),
        Some("strict") => Ok(SameSite::Strict),
        Some(other) => Err(format!("unknown sameSite {other:?}")),
    }
}

fn priority(text: Option<&str>) -> Result<CookiePriority, String> {
    match text.map(str::to_ascii_lowercase).as_deref() {
        None | Some("" | "medium") => Ok(CookiePriority::Medium),
        Some("low") => Ok(CookiePriority::Low),
        Some("high") => Ok(CookiePriority::High),
        Some(other) => Err(format!("unknown priority {other:?}")),
    }
}

/// A top-level site, as text or as `{topLevelSite}` (Chrome's extension API and CDP).
fn partition_key(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(site) if !site.is_empty() => Some(site.clone()),
        Value::Object(key) => key
            .get("topLevelSite")
            .and_then(Value::as_str)
            .map(str::to_string),
        _ => None,
    }
}

const HTTP_ONLY: &str = "#HttpOnly_";

fn parse_netscape(text: &str) -> Parsed {
    let mut parsed = Parsed::default();
    for (index, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        let (http_only, line) = match line.strip_prefix(HTTP_ONLY) {
            Some(rest) => (true, rest),
            None => (false, line),
        };
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        match netscape_cookie(line, http_only) {
            Ok(cookie) => parsed.cookies.push(cookie),
            Err(reason) => parsed.skipped.push(Skipped {
                entry: index + 1,
                reason,
            }),
        }
    }
    parsed
}

fn netscape_flag(text: &str) -> Result<bool, String> {
    match text.to_ascii_uppercase().as_str() {
        "TRUE" => Ok(true),
        "FALSE" => Ok(false),
        _ => Err(format!("{text:?} is not TRUE or FALSE")),
    }
}

fn netscape_cookie(line: &str, http_only: bool) -> Result<Cookie, String> {
    let mut parts: Vec<&str> = line.split('\t').collect();
    if parts.len() == 6 {
        parts.push("");
    }
    let [domain, subdomains, path, secure, expires, name, value] = parts[..] else {
        return Err(format!(
            "{} fields, expected 7 separated by tabs",
            parts.len()
        ));
    };
    let expires: i64 = expires
        .trim()
        .parse()
        .map_err(|_| format!("expiry {expires:?} is not a number"))?;
    let mut domain = domain.trim().to_string();
    if domain.is_empty() {
        return Err("no domain".into());
    }
    match netscape_flag(subdomains)? {
        true if !domain.starts_with('.') => domain.insert(0, '.'),
        false => domain = domain.trim_start_matches('.').to_string(),
        true => {}
    }
    #[allow(clippy::cast_precision_loss)]
    let expires = (expires > 0).then_some(expires as f64);
    Ok(Cookie {
        name: name.to_string(),
        value: value.to_string(),
        domain,
        path: if path.is_empty() {
            "/".into()
        } else {
            path.to_string()
        },
        expires,
        http_only,
        secure: netscape_flag(secure)?,
        same_site: SameSite::Unspecified,
        priority: CookiePriority::Medium,
        partition_key: None,
        created: None,
        last_access: None,
    })
}

fn write_netscape(cookies: &[Cookie]) -> String {
    let upper = |on: bool| if on { "TRUE" } else { "FALSE" };
    let mut out = String::from("# Netscape HTTP Cookie File\n");
    for cookie in cookies {
        #[allow(clippy::cast_possible_truncation)]
        let expires = cookie.expires.map_or(0, |secs| secs as i64);
        let _ = writeln!(
            out,
            "{}{}\t{}\t{}\t{}\t{}\t{}\t{}",
            if cookie.http_only { HTTP_ONLY } else { "" },
            cookie.domain,
            upper(cookie.domain.starts_with('.')),
            cookie.path,
            upper(cookie.secure),
            expires,
            cookie.name,
            cookie.value,
        );
    }
    out
}
