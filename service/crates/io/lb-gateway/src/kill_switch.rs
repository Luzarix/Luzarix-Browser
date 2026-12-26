//! The kill switch of a route: when its way changes or the route ends, every open session of the route ends at
//! once, so no stream goes on through a way the profile no longer has.

use tokio::sync::watch;

/// The switch of one route.
#[derive(Debug)]
pub struct KillSwitch {
    cuts: watch::Sender<u64>,
}

impl Default for KillSwitch {
    fn default() -> Self {
        KillSwitch {
            cuts: watch::Sender::new(0),
        }
    }
}

impl KillSwitch {
    /// Ends every session watching this switch.
    pub fn cut(&self) {
        self.cuts.send_modify(|count| *count += 1);
    }

    /// A watch for cuts made from now on.
    pub fn watch(&self) -> Cut {
        Cut(self.cuts.subscribe())
    }
}

/// A session's watch of its route's switch.
#[derive(Debug, Clone)]
pub struct Cut(watch::Receiver<u64>);

impl Cut {
    /// Resolves on the next cut, or when the route is gone.
    pub async fn cut(&mut self) {
        let _ = self.0.changed().await;
    }
}
