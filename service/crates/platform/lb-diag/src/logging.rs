//! `tracing` to JSON lines in a rotated file.

use std::io;
use std::path::Path;

use tracing::Subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;

use crate::rotating_file::{DEFAULT_KEEP, DEFAULT_MAX_BYTES, RotatingFile};

/// Environment variable with a filter that overrides the default (`info`, or `lbd=debug,lb_gateway=trace`).
pub const FILTER_VARIABLE: &str = "LB_LOG";

/// A subscriber that writes JSON lines to `<dir>/<stem>.log`: time, level, target (the component), the fields of the
/// current span (`profile_id`, `request_id`, …) and the event's fields with its message.
pub fn json_subscriber(
    dir: &Path,
    stem: &str,
    default_filter: &str,
) -> io::Result<impl Subscriber + Send + Sync> {
    let writer = RotatingFile::open(dir, stem, DEFAULT_MAX_BYTES, DEFAULT_KEEP)?;
    let filter = std::env::var(FILTER_VARIABLE).unwrap_or_else(|_| default_filter.to_string());
    let layer = tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_current_span(true)
        .with_span_list(false)
        .with_target(true)
        .with_ansi(false)
        .with_writer(writer);
    Ok(tracing_subscriber::registry()
        .with(EnvFilter::new(filter))
        .with(layer))
}

/// Installs [`json_subscriber`] as the process-wide subscriber.
pub fn init(dir: &Path, stem: &str, default_filter: &str) -> io::Result<()> {
    let subscriber = json_subscriber(dir, stem, default_filter)?;
    tracing::subscriber::set_global_default(subscriber).map_err(io::Error::other)
}
