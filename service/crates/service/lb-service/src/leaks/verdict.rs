//! What the facts of a leak check mean.

use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use lb_api::methods::profiles::check_leaks::{LeakCheck, LeakFinding, LeakVerdict};
use lb_platform::sockets::Socket;

use super::probe::Found;
use super::watch::Seen;

fn finding(check: LeakCheck, verdict: LeakVerdict, values: Vec<String>) -> LeakFinding {
    LeakFinding {
        check,
        verdict,
        values,
        reason: None,
    }
}

fn unknown(check: LeakCheck, reason: &str) -> LeakFinding {
    LeakFinding {
        reason: Some(reason.to_string()),
        ..finding(check, LeakVerdict::Unknown, Vec::new())
    }
}

/// TCP only to `allowed` (the profile's gateway and its DNS endpoint), UDP sockets only on loopback.
pub(super) fn connections(seen: &Seen, allowed: &[SocketAddr]) -> LeakFinding {
    let check = LeakCheck::Connections;
    let sockets = match seen {
        Ok(sockets) => sockets,
        Err(reason) => return unknown(check, reason),
    };
    let past: BTreeSet<String> = sockets
        .iter()
        .filter_map(|socket| match socket {
            Socket::Connection { remote } => {
                (!allowed.contains(remote)).then(|| format!("tcp {remote}"))
            }
            Socket::Datagrams { local } => {
                (!local.ip().is_loopback()).then(|| format!("udp {local}"))
            }
        })
        .collect();
    if past.is_empty() {
        finding(check, LeakVerdict::Ok, Vec::new())
    } else {
        finding(check, LeakVerdict::Leak, past.into_iter().collect())
    }
}

/// The addresses a candidate line names: its own and the related one (`raddr`); `.local` names and `0.0.0.0` hide one.
fn addresses(candidate: &str) -> impl Iterator<Item = IpAddr> {
    let words: Vec<&str> = candidate.split_whitespace().collect();
    let related = words
        .iter()
        .position(|word| *word == "raddr")
        .map(|at| at + 1);
    [Some(4), related]
        .into_iter()
        .flatten()
        .filter_map(|at| words.get(at)?.parse::<IpAddr>().ok())
        .filter(|address| !address.is_unspecified())
        .collect::<Vec<_>>()
        .into_iter()
}

/// No address of this computer, and the public ones are those sites see. `lan` is the address the profile claims in
/// its home network (this computer may have the same one by chance).
pub(super) fn webrtc(
    page: &Found,
    own: &Result<Vec<IpAddr>, String>,
    lan: IpAddr,
    exit: &[IpAddr],
) -> LeakFinding {
    let check = LeakCheck::Webrtc;
    let (candidates, own) = match (page, own) {
        (Ok(candidates), Ok(own)) => (candidates, own),
        (Err(reason), _) | (_, Err(reason)) => return unknown(check, reason),
    };
    let shown: BTreeSet<IpAddr> = candidates
        .iter()
        .flat_map(|line| addresses(line))
        .filter(|address| *address != lan && !exit.contains(address))
        .collect();
    let list = |of: &mut dyn Iterator<Item = &IpAddr>| of.map(ToString::to_string).collect();
    let ours: Vec<String> = list(&mut shown.iter().filter(|a| own.contains(a)));
    if !ours.is_empty() {
        return finding(check, LeakVerdict::Leak, ours);
    }
    if shown.is_empty() {
        let seen: BTreeSet<IpAddr> = candidates.iter().flat_map(|line| addresses(line)).collect();
        return finding(check, LeakVerdict::Ok, list(&mut seen.iter()));
    }
    if exit.is_empty() {
        return unknown(check, "no IP service told the exit address");
    }
    finding(check, LeakVerdict::Differs, list(&mut shown.iter()))
}

/// The name the page asked for did not reach this computer's resolver.
pub(super) fn dns(page: &Found, asked: Result<bool, String>, name: &str) -> LeakFinding {
    let check = LeakCheck::Dns;
    match (page, asked) {
        (_, Ok(true)) => finding(check, LeakVerdict::Leak, vec![name.to_string()]),
        (Ok(_), Ok(false)) => finding(check, LeakVerdict::Ok, Vec::new()),
        (Err(reason), _) => unknown(check, reason),
        (_, Err(reason)) => unknown(check, &reason),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const LAN: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 168, 1, 23));

    fn ip(text: &str) -> IpAddr {
        text.parse().expect("address")
    }

    fn line(address: &str, rest: &str) -> String {
        format!("candidate:1 1 udp 2113937151 {address} 51000 typ {rest}")
    }

    fn verdict_of(lines: &[String], exit: &[&str]) -> LeakFinding {
        let own = Ok(vec![ip("192.168.0.7"), ip("fe80::1")]);
        let exit: Vec<IpAddr> = exit.iter().map(|text| ip(text)).collect();
        webrtc(&Ok(lines.to_vec()), &own, LAN, &exit)
    }

    #[test]
    fn hidden_names_the_claimed_address_and_the_exit_are_no_leak() {
        let lines = [
            line("0b1c.local", "host generation 0"),
            line("192.168.1.23", "host generation 0"),
            line("203.0.113.5", "srflx raddr 0.0.0.0 rport 0"),
        ];
        let found = verdict_of(&lines, &["203.0.113.5"]);
        assert_eq!(found.verdict, LeakVerdict::Ok);
        assert_eq!(found.values, ["192.168.1.23", "203.0.113.5"]);
        assert_eq!(verdict_of(&[], &[]).verdict, LeakVerdict::Ok);
    }

    #[test]
    fn an_address_of_this_computer_is_a_leak_also_as_the_related_one() {
        let lines = [line("203.0.113.5", "srflx raddr 192.168.0.7 rport 5000")];
        let found = verdict_of(&lines, &["203.0.113.5"]);
        assert_eq!(found.verdict, LeakVerdict::Leak);
        assert_eq!(found.values, ["192.168.0.7"]);
    }

    #[test]
    fn another_public_address_differs_and_needs_the_exit_to_tell() {
        let lines = [line("198.51.100.9", "srflx raddr 0.0.0.0 rport 0")];
        let found = verdict_of(&lines, &["203.0.113.5"]);
        assert_eq!(found.verdict, LeakVerdict::Differs);
        assert_eq!(found.values, ["198.51.100.9"]);
        assert_eq!(verdict_of(&lines, &[]).verdict, LeakVerdict::Unknown);
    }

    #[test]
    fn only_the_gateway_and_loopback_are_allowed() {
        let gateway: SocketAddr = "127.0.0.1:40100".parse().expect("address");
        let at = |text: &str| text.parse::<SocketAddr>().expect("address");
        let inside = [
            Socket::Connection { remote: gateway },
            Socket::Datagrams {
                local: at("[::1]:6000"),
            },
        ];
        let mut seen: HashSet<Socket> = inside.into_iter().collect();
        let found = connections(&Ok(seen.clone()), &[gateway]);
        assert_eq!(found.verdict, LeakVerdict::Ok);
        seen.insert(Socket::Connection {
            remote: at("198.51.100.9:443"),
        });
        seen.insert(Socket::Datagrams {
            local: at("0.0.0.0:5353"),
        });
        let found = connections(&Ok(seen), &[gateway]);
        assert_eq!(found.verdict, LeakVerdict::Leak);
        assert_eq!(found.values, ["tcp 198.51.100.9:443", "udp 0.0.0.0:5353"]);
        let found = connections(&Err("no table".into()), &[gateway]);
        assert_eq!(found.reason.as_deref(), Some("no table"));
    }

    #[test]
    fn a_name_the_system_was_asked_for_is_a_leak() {
        let page: Found = Ok(Vec::new());
        let failed: Found = Err("no tab".into());
        assert_eq!(dns(&page, Ok(false), "n").verdict, LeakVerdict::Ok);
        assert_eq!(dns(&failed, Ok(true), "n").verdict, LeakVerdict::Leak);
        assert_eq!(dns(&failed, Ok(false), "n").verdict, LeakVerdict::Unknown);
    }
}
