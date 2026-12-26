//! The system of the device a route leaves by, told by services that show a caller its own TCP handshake. The order
//! of the options names the family; Windows and Apple share one order when timestamps are on, there the TTL decides
//! (Windows starts at 128, the others at 64).

use std::sync::Arc;
use std::time::Duration;

use lb_profile_schema::exit_system::ExitSystem;
use lb_upstream::Upstream;
use serde::Deserialize;
use tokio::task::JoinSet;
use tokio::time::timeout;
use tokio_native_tls::TlsConnector;

use crate::asking;

/// The services asked, in this order: each answers with the caller's own SYN ([`Answer`]).
pub const SYSTEM_SERVICES: [&str; 2] = [
    "https://tls.peet.ws/api/all",
    "https://tcpip.incolumitas.com/classify?detail=1",
];

/// How long a service is waited for before the next is asked too: the first took 0.3 s at best and 9 s at worst without
/// any proxy (2026-12-26).
const NEXT: Duration = Duration::from_millis(2500);

/// The forms of the answers.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Answer {
    /// `tls.peet.ws`
    Named { tcpip: Handshake },
    /// `tcpip.incolumitas.com`: the options as letters, `M1240,N,W8,N,N,S,`.
    Lettered { fp: Letters },
}

#[derive(Debug, Deserialize)]
struct Handshake {
    tcp_syn: Syn,
}

#[derive(Debug, Deserialize)]
struct Letters {
    ip_ttl: u8,
    tcp_options: String,
}

#[derive(Debug, PartialEq, Deserialize)]
struct Syn {
    ttl: u8,
    options: Vec<String>,
}

impl From<Answer> for Syn {
    fn from(answer: Answer) -> Syn {
        match answer {
            Answer::Named { tcpip } => tcpip.tcp_syn,
            Answer::Lettered { fp } => Syn {
                ttl: fp.ip_ttl,
                options: fp.tcp_options.split(',').filter_map(name).collect(),
            },
        }
    }
}

/// The name of an option written as a letter, with its value behind it.
fn name(option: &str) -> Option<String> {
    let name = match option.chars().next()? {
        'M' => "mss",
        'N' => "nop",
        'W' => "wscale",
        'S' => "sackOK",
        'T' => "timestamp",
        'E' => "eol",
        _ => "other",
    };
    Some(name.into())
}

/// Asks `services` through `upstream`, the next one when those before stay silent; `None` when none of them tells a
/// known family within `limit`.
pub async fn exit_system(
    upstream: Arc<dyn Upstream>,
    services: &[impl AsRef<str>],
    extra_roots: &[Vec<u8>],
    limit: Duration,
) -> Option<ExitSystem> {
    let tls = lb_upstream::tls::connector(extra_roots).ok()?;
    let mut asked = JoinSet::new();
    let mut left = services.iter().map(|service| service.as_ref().to_string());
    let first = async {
        loop {
            if let Some(service) = left.next() {
                asked.spawn(ask(upstream.clone(), tls.clone(), service));
            } else if asked.is_empty() {
                return None;
            }
            let wait = if left.len() > 0 { NEXT } else { limit };
            if let Ok(Some(Ok(Some(system)))) = timeout(wait, asked.join_next()).await {
                return Some(system);
            }
        }
    };
    timeout(limit, first).await.ok().flatten()
}

async fn ask(
    upstream: Arc<dyn Upstream>,
    tls: TlsConnector,
    service: String,
) -> Option<ExitSystem> {
    let text = asking::get(upstream.as_ref(), &tls, &service).await?;
    family(&read(&text)?)
}

fn read(text: &str) -> Option<Syn> {
    serde_json::from_str::<Answer>(text).ok().map(Syn::from)
}

fn family(syn: &Syn) -> Option<ExitSystem> {
    let options: Vec<&str> = syn.options.iter().map(String::as_str).collect();
    match options.as_slice() {
        ["mss", "sackOK", ..] => Some(ExitSystem::Linux),
        ["mss", "nop", "wscale", ..] if syn.ttl > 64 => Some(ExitSystem::Windows),
        ["mss", "nop", "wscale", ..] => Some(ExitSystem::Apple),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn syn(ttl: u8, options: &str) -> Syn {
        Syn {
            ttl,
            options: options.split(',').map(String::from).collect(),
        }
    }

    #[test]
    fn the_handshakes_of_the_families_are_told_apart() {
        let known = [
            (113, "mss,nop,wscale,nop,nop,sackOK", ExitSystem::Windows),
            (
                120,
                "mss,nop,wscale,nop,nop,timestamp,sackOK",
                ExitSystem::Windows,
            ),
            (51, "mss,sackOK,timestamp,nop,wscale", ExitSystem::Linux),
            (
                52,
                "mss,nop,wscale,nop,nop,timestamp,sackOK,eol",
                ExitSystem::Apple,
            ),
        ];
        for (ttl, options, family_of) in known {
            assert_eq!(
                family(&syn(ttl, options)),
                Some(family_of),
                "{ttl} {options}"
            );
        }
        assert_eq!(family(&syn(64, "mss")), None);
    }

    #[test]
    fn both_forms_of_an_answer_tell_the_same() {
        let named = r#"{"ip":"x","tcpip":{"tcp_syn":{"ttl":113,"options":["mss","nop","wscale","nop","nop","sackOK"]}}}"#;
        let lettered = r#"{"details":{},"fp":{"ip_ttl":113,"tcp_options":"M1240,N,W8,N,N,S,","tcp_mss":1240}}"#;
        assert_eq!(read(named), read(lettered));
        assert_eq!(read(named), Some(syn(113, "mss,nop,wscale,nop,nop,sackOK")));
        assert_eq!(read("{}"), None);
    }
}
