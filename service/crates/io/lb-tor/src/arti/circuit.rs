//! A circuit of the client, held for one profile.

use std::fmt;
use std::sync::Arc;

use arti_client::{ErrorKind, HasKind};
use lb_profile_schema::locale::CountryCode;
use lb_socks::{Address, Destination};
use lb_upstream::{Connecting, Tunnel, UpstreamError, UpstreamResult};
use tor_cell::relaycell::msg::IpVersionPreference;
use tor_circmgr::isolation::StreamIsolation;
use tor_circmgr::{ClientDataTunnel, IsolationToken, TargetPort};
use tor_linkspec::HasRelayIds;
use tor_netdir::Timeliness;
use tor_proto::client::stream::StreamParameters;

use super::Client;
use super::exits::has_exit;
use crate::network::{Circuit, NoCircuit};
use crate::prompt::Prompt;

/// Ports an exit has to let through: those of web pages, and the usual others of sites, mail and messengers. Where no exit
/// lets all of them through, the first two are enough.
const WANTED: [u16; 8] = [443, 80, 8443, 8080, 5222, 5228, 993, 465];
const NEEDED: usize = 2;

/// A circuit of its own: an isolation token that nothing else has keeps every other user of the client out of it.
pub(super) async fn build(
    client: &Arc<Client>,
    country: Option<&CountryCode>,
) -> Result<Arc<dyn Circuit>, NoCircuit> {
    let failed = |e: &dyn fmt::Display| NoCircuit::Failed(e.to_string());
    let directory = client.dirmgr().map_err(|e| failed(&e))?;
    let relays = directory.netdir(Timeliness::Timely);
    let relays = relays.map_err(|e| failed(&e))?;
    let circuits = client.circmgr().map_err(|e| failed(&e))?;
    let code = country.map(|country| country.0.parse());
    let code = code.transpose().map_err(|e| failed(&e))?;
    let wanted: &[u16] = match has_exit(&relays, country, &WANTED) {
        true => &WANTED,
        false => &WANTED[..NEEDED],
    };
    if let Some(country) = country
        && !has_exit(&relays, Some(country), wanted)
    {
        return Err(NoCircuit::NoExit(country.clone()));
    }
    let ports: Vec<TargetPort> = wanted.iter().map(|port| TargetPort::ipv4(*port)).collect();
    let alone = StreamIsolation::builder()
        .stream_isolation(Box::new(IsolationToken::new()))
        .build()
        .map_err(|e| failed(&e))?;
    let tunnel = circuits.get_or_launch_exit(relays.as_ref().into(), &ports, alone, code);
    let tunnel = tunnel.await.map_err(|e| failed(&e))?;
    let last = tunnel.as_ref().last_hop_info().map_err(|e| failed(&e))?;
    let exit = last.map(|relay| identity(&relay)).unwrap_or_default();
    Ok(Arc::new(ArtiCircuit { tunnel, exit }))
}

fn identity(relay: &impl HasRelayIds) -> String {
    relay.identities().map(|id| id.to_string()).collect()
}

struct ArtiCircuit {
    tunnel: ClientDataTunnel,
    exit: String,
}

impl fmt::Debug for ArtiCircuit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArtiCircuit(..)")
    }
}

impl ArtiCircuit {
    async fn stream(&self, target: &Destination) -> UpstreamResult<Tunnel> {
        let host = match &target.address {
            Address::V4(ip) => ip.to_string(),
            Address::V6(ip) => ip.to_string(),
            Address::Domain(name) => name.clone(),
        };
        let mut how = StreamParameters::new();
        how.ip_version(IpVersionPreference::Ipv4Only);
        let stream = self.tunnel.begin_stream(&host, target.port, Some(how));
        match stream.await {
            Ok(stream) => Ok(Box::new(Prompt::of(stream))),
            Err(problem) => Err(failure(problem.kind(), &problem)),
        }
    }
}

impl Circuit for ArtiCircuit {
    fn exit(&self) -> &str {
        &self.exit
    }

    fn connect<'a>(&'a self, target: &'a Destination) -> Connecting<'a> {
        Box::pin(self.stream(target))
    }

    fn has_ended(&self) -> bool {
        self.tunnel.is_closed()
    }

    fn end(&self) {
        self.tunnel.terminate();
    }
}

/// What the exit said, as a proxy would have said it.
fn failure(kind: ErrorKind, problem: &dyn fmt::Display) -> UpstreamError {
    match kind {
        ErrorKind::RemoteConnectionRefused | ErrorKind::ExitPolicyRejected => {
            UpstreamError::Refused(problem.to_string())
        }
        ErrorKind::RemoteHostResolutionFailed | ErrorKind::RemoteHostNotFound => {
            UpstreamError::Resolve(problem.to_string())
        }
        ErrorKind::ExitTimeout | ErrorKind::RemoteNetworkTimeout => {
            UpstreamError::Timeout("the target did not answer the exit")
        }
        // The exit is busy, the circuit has ended, the way from the exit is broken.
        _ => UpstreamError::Unreached(problem.to_string()),
    }
}
