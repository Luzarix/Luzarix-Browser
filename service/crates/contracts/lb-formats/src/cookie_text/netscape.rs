//! Netscape `cookies.txt`: one cookie per line, seven fields separated by tabs, `#HttpOnly_` before the domain of
//! HttpOnly cookies, other `#` lines are comments.

use std::fmt::Write as _;

use lb_api::methods::cookies::cookie::{Cookie, CookiePriority, SameSite};

use super::{Parsed, Skipped};

const HTTP_ONLY: &str = "#HttpOnly_";

pub(super) fn parse_netscape(text: &str) -> Parsed {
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

pub(super) fn write_netscape(cookies: &[Cookie]) -> String {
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
