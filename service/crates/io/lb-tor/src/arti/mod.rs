//! The real network: `arti`, the Tor Project's client written for use inside other programs. It is a client only: it
//! listens nowhere and carries nobody else's traffic.

mod circuit;
mod exits;
mod held;
mod status;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use arti_client::config::{ConfigBuildError, TorClientConfigBuilder};
use arti_client::{DormantMode, HasKind, TorClient, TorClientConfig};
use futures_util::StreamExt;
use lb_api::methods::tor::countries::TorCountryList;
use lb_profile_schema::locale::CountryCode;
use tokio::sync::watch;
use tor_rtcompat::PreferredRuntime;

use self::held::Held;
use crate::network::{Circuit, Doing, Network, NoCircuit, Progress, Trouble};

type Client = TorClient<PreferredRuntime>;

/// How long a client that takes another one's place may take to be ready; it has the list of relays already.
const READY: Duration = Duration::from_secs(30);

/// The client, made when it is needed first.
pub struct ArtiNetwork {
    /// Its folder: the list of relays, the first relays it has chosen, the countries with exits.
    folder: PathBuf,
    client: Held<Client>,
    progress: watch::Sender<Progress>,
}

impl std::fmt::Debug for ArtiNetwork {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ArtiNetwork")
            .field("folder", &self.folder)
            .finish_non_exhaustive()
    }
}

impl ArtiNetwork {
    /// A client that keeps its files in `folder`.
    pub fn at(folder: PathBuf) -> ArtiNetwork {
        ArtiNetwork {
            folder,
            client: Held::default(),
            progress: watch::Sender::default(),
        }
    }

    fn config(&self) -> Result<TorClientConfig, ConfigBuildError> {
        let (state, cache) = (self.folder.join("state"), self.folder.join("cache"));
        TorClientConfigBuilder::from_directories(state, cache).build()
    }

    async fn made(&self) -> Result<Arc<Client>, Trouble> {
        let config = self.config().map_err(|e| status::other(&e))?;
        let client = TorClient::builder().config(config);
        let client = client.create_unbootstrapped_async().await;
        let client = client.map_err(|e| status::trouble(e.kind(), &e))?;
        let (mut events, progress) = (client.bootstrap_events(), self.progress.clone());
        tokio::spawn(async move {
            while let Some(now) = events.next().await {
                progress.send_replace(status::progress(&now));
            }
        });
        Ok(client)
    }

    /// The next client, after one that finds no way any more.
    async fn next(&self) -> Result<Arc<Client>, Trouble> {
        tracing::info!("the client of Tor is made anew");
        let client = self.made().await?;
        // If this fails, no circuit is found either, and that is told.
        let _ = tokio::time::timeout(READY, client.bootstrap()).await;
        self.progress
            .send_replace(status::progress(&client.bootstrap_status()));
        Ok(client)
    }

    async fn connected(&self) -> Result<(), Trouble> {
        let client = self.client.or_make(Box::pin(self.made())).await?;
        client.set_dormant(DormantMode::Normal);
        let connected = client.bootstrap().await;
        connected.map_err(|e| status::trouble(e.kind(), &e))?;
        self.progress
            .send_replace(status::progress(&client.bootstrap_status()));
        exits::write_down(&client, &self.folder);
        Ok(())
    }
}

impl Network for ArtiNetwork {
    fn connect(&self) -> Doing<'_, Result<(), Trouble>> {
        Box::pin(self.connected())
    }

    fn progress(&self) -> watch::Receiver<Progress> {
        self.progress.subscribe()
    }

    fn rest(&self) {
        if let Some(client) = self.client.get() {
            client.set_dormant(DormantMode::Soft);
        }
    }

    fn circuit<'a>(
        &'a self,
        country: Option<&'a CountryCode>,
    ) -> Doing<'a, Result<Arc<dyn Circuit>, NoCircuit>> {
        Box::pin(self.client.circuit(
            || Box::pin(self.next()),
            move |client| Box::pin(async move { circuit::build(&client, country).await }),
        ))
    }

    fn countries(&self) -> Option<TorCountryList> {
        exits::written_down(&self.folder)
    }
}
