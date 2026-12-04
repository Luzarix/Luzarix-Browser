//! A second line of defence for text that leaves the computer in a diagnostic bundle: passwords in URLs and values of
//! secret-looking fields are replaced by `***`. Secrets should never be there in the first place ([`crate::Secret`]).

/// Field names whose values are replaced (case-insensitive substring match on the name).
const SECRET_NAMES: [&str; 6] = [
    "password",
    "passwd",
    "token",
    "secret",
    "authorization",
    "data_key",
];

/// `text` with URL passwords and secret field values replaced by `***`.
pub fn redact(text: &str) -> String {
    text.lines().map(redact_line).collect::<Vec<_>>().join("\n")
        + if text.ends_with('\n') { "\n" } else { "" }
}

fn redact_line(line: &str) -> String {
    redact_fields(&redact_url_passwords(line))
}

/// `scheme://user:password@host` → `scheme://user:***@host`.
fn redact_url_passwords(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("://") {
        let (head, tail) = rest.split_at(start + 3);
        out.push_str(head);
        let end = tail
            .find(|c: char| c.is_whitespace() || c == '"' || c == '/')
            .unwrap_or(tail.len());
        let authority = &tail[..end];
        match (authority.rfind('@'), authority.find(':')) {
            (Some(at), Some(colon)) if colon < at => {
                out.push_str(&authority[..=colon]);
                out.push_str("***");
                out.push_str(&authority[at..]);
            }
            _ => out.push_str(authority),
        }
        rest = &tail[end..];
    }
    out.push_str(rest);
    out
}

/// `"password": "x"`, `token=x`, `Authorization: Bearer x` → the value replaced.
fn redact_fields(line: &str) -> String {
    let lower = line.to_ascii_lowercase();
    let Some((name_at, name)) = SECRET_NAMES
        .iter()
        .filter_map(|name| lower.find(name).map(|at| (at, *name)))
        .min()
    else {
        return line.to_string();
    };
    let after = &line[name_at..];
    let Some(sep) = after.find([':', '=']) else {
        return line.to_string();
    };
    let value_start = name_at + sep + 1;
    let value = &line[value_start..];
    let trimmed = value.trim_start_matches([' ', '"']);
    let skip = value.len() - trimmed.len();
    if name == "authorization" {
        return format!("{}{}***", &line[..value_start], &value[..skip]);
    }
    let end = trimmed
        .find(['"', ',', '}', '&', ' '])
        .unwrap_or(trimmed.len());
    let end = if end == 0 { trimmed.len() } else { end };
    let tail = redact_fields(&trimmed[end..]);
    format!("{}{}***{}", &line[..value_start], &value[..skip], tail)
}
