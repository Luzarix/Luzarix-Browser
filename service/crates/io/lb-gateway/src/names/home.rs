//! Names of the home network: `router.local`, `printer`. Windows looks for them there, asks every device several times
//! and says "no such name" after more than two seconds. A name server on the internet knows none of them and says so
//! at once, which a page that looks around the network can time. They are answered here, as late, and never leave.

use std::time::Duration;

/// How long Windows looks before it gives up: three questions to the whole network, 750 ms each.
const LOOKED_FOR: Duration = Duration::from_millis(2_270);

/// Whether `host` is a name of the home network: one label, or anything under `.local`.
pub(crate) fn is_of_home(host: &str) -> bool {
    let host = host.strip_suffix('.').unwrap_or(host);
    !host.is_empty()
        && host
            .rsplit_once('.')
            .is_none_or(|(_, last)| last.eq_ignore_ascii_case("local"))
}

/// The time the search takes.
pub(super) async fn search() {
    tokio::time::sleep(LOOKED_FOR).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_the_home_network() {
        for name in ["printer", "router.local", "a.b.LOCAL.", "local"] {
            assert!(is_of_home(name), "{name}");
        }
        for name in ["", ".", "example.com", "local.example.com", "nolocal.io"] {
            assert!(!is_of_home(name), "{name}");
        }
    }
}
